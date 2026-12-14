// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Bytes;
use uuid::Uuid;

use crate::crypto::{self, HandshakeKeypair, SecureChannel};
use crate::keepawake::AwakeGuard;
use crate::local_stream::LocalStream;
use crate::protocol::{self, InputEvent, Message, KIND_JSON, PROTOCOL_VERSION};
use crate::settings::DEFAULT_PORT;
use crate::state::AppState;
use crate::util;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerInfo {
    pub host_name: String,
    pub host_os: String,
    pub addr: String,
    pub connected_at: u64,
    pub monitor_name: String,
    pub width: u32,
    pub height: u32,
    pub stream_port: u16,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionState {
    pub phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<ViewerInfo>,
}

impl ConnectionState {
    pub fn idle() -> Self {
        Self {
            phase: "idle".to_string(),
            message: None,
            info: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FrameEvent {
    seq: u64,
    data: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LatencyEvent {
    rtt_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct VideoInfoEvent {
    width: u32,
    height: u32,
    monitor_name: String,
}

pub enum ViewerOutbound {
    Input(InputEvent),
    Json(Message),
}

pub struct ViewerHandle {
    pub id: String,
    pub info: ViewerInfo,
    pub stop_tx: watch::Sender<bool>,
    pub out_tx: mpsc::Sender<ViewerOutbound>,
    _stream: LocalStream,
    _awake: AwakeGuard,
}

impl ViewerHandle {
    pub fn stop(&self) {
        let _ = self.stop_tx.send(true);
    }
}

pub async fn connect(
    app: AppHandle,
    addresses: &[String],
    pin: &str,
    device_name: String,
    device_id: String,
) -> Result<ViewerHandle> {
    let mut candidates: Vec<String> = Vec::new();
    for address in addresses {
        let normalized = normalize_address(address)?;
        if !candidates.contains(&normalized) {
            candidates.push(normalized);
        }
    }
    if candidates.is_empty() {
        bail!("请输入被控端地址");
    }

    let mut stream = None;
    let mut last_error = None;
    for candidate in &candidates {
        match tokio::time::timeout(Duration::from_secs(4), TcpStream::connect(candidate)).await {
            Ok(Ok(connected)) => {
                stream = Some((connected, candidate.clone()));
                break;
            }
            Ok(Err(err)) => last_error = Some(anyhow!("无法连接 {candidate}：{err}")),
            Err(_) => last_error = Some(anyhow!("连接 {candidate} 超时")),
        }
    }

    let (mut stream, address) =
        stream.ok_or_else(|| last_error.unwrap_or_else(|| anyhow!("无法连接被控端")))?;
    stream.set_nodelay(true).ok();

    let hello = read_plain(&mut stream, 8).await?;
    let (host_name, host_os, public_key, salt, monitors, selected_monitor) = match hello {
        Message::ServerHello {
            version,
            device_name,
            os,
            public_key,
            salt,
            monitors,
            monitor_id,
            ..
        } => {
            if version != PROTOCOL_VERSION {
                bail!("协议版本不匹配（主机 {version}，本机 {PROTOCOL_VERSION}），请在两台设备上使用同一版本");
            }
            (device_name, os, public_key, salt, monitors, monitor_id)
        }
        Message::Error { message } => bail!(message),
        _ => bail!("主机返回了意外的握手消息"),
    };

    let host_public = crypto::decode_key(&public_key)?;
    let salt = crypto::decode_salt(&salt)?;

    let keys = HandshakeKeypair::generate();
    let viewer_public = keys.public;
    let proof = crypto::auth_proof(pin, &salt, &host_public, &viewer_public);

    protocol::write_message_plain(
        &mut stream,
        &Message::Auth {
            version: PROTOCOL_VERSION.to_string(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            device_name,
            device_id,
            os: util::current_os().to_string(),
            public_key: crypto::encode_public(&viewer_public),
            proof: STANDARD.encode(proof),
        },
    )
    .await?;

    let response = read_plain(&mut stream, 10).await?;
    match response {
        Message::AuthOk { proof } => {
            let received = crypto::decode_proof(&proof)?;
            let expected = crypto::auth_ok_proof(pin, &salt, &host_public, &viewer_public);
            if !util::ct_eq(&expected, &received) {
                bail!("主机身份校验失败，可能遭到中间人攻击");
            }
        }
        Message::AuthErr { message } | Message::Error { message } => bail!(message),
        _ => bail!("主机返回了意外的认证结果"),
    }

    let shared = keys.shared(&host_public)?;
    let (host_to_viewer, viewer_to_host) =
        crypto::derive_session_keys(&shared, &salt, &host_public, &viewer_public);

    let monitor = monitors
        .iter()
        .find(|monitor| Some(monitor.id) == selected_monitor)
        .or_else(|| monitors.iter().find(|monitor| monitor.is_primary));

    let local_stream = LocalStream::start().await?;
    let frame_tx = local_stream.sender();
    // Keep the viewer machine awake for the whole session; a sleeping Mac or
    // PC silently drops the TCP connection and looks like a random disconnect.
    let awake = AwakeGuard::acquire("a remote session is active");

    let info = ViewerInfo {
        host_name,
        host_os,
        addr: address.clone(),
        connected_at: util::now_ms(),
        monitor_name: monitor
            .map(|monitor| monitor.name.clone())
            .unwrap_or_else(|| "远程显示器".to_string()),
        width: monitor.map(|monitor| monitor.width).unwrap_or(0),
        height: monitor.map(|monitor| monitor.height).unwrap_or(0),
        stream_port: local_stream.port,
    };
    log::info!(
        "viewer connected to {} ({}, {}x{})",
        info.addr,
        info.host_name,
        info.width,
        info.height
    );

    let (read_half, write_half) = stream.into_split();
    let (out_tx, mut out_rx) = mpsc::channel::<ViewerOutbound>(256);
    let (stop_tx, stop_rx) = watch::channel(false);
    let id = Uuid::new_v4().to_string();

    {
        let mut writer_stop = stop_rx.clone();
        let writer_stop_tx = stop_tx.clone();
        tauri::async_runtime::spawn(async move {
            let mut writer = write_half;
            let mut channel = SecureChannel::new(viewer_to_host, host_to_viewer);
            let mut heartbeat = tokio::time::interval(Duration::from_secs(2));
            heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

            loop {
                tokio::select! {
                    _ = writer_stop.changed() => {
                        log::info!("viewer writer stopped");
                        break;
                    }
                    _ = heartbeat.tick() => {
                        let ping = Message::Ping { nonce: util::now_ms() };
                        match tokio::time::timeout(
                            Duration::from_secs(10),
                            protocol::write_secure(&mut writer, &mut channel, &ping),
                        )
                        .await
                        {
                            Ok(Ok(())) => {}
                            Ok(Err(err)) => {
                                log::warn!("viewer writer ended (heartbeat): {err}");
                                break;
                            }
                            Err(_) => {
                                log::warn!("viewer writer timed out (heartbeat)");
                                break;
                            }
                        }
                    }
                    outbound = out_rx.recv() => {
                        let Some(outbound) = outbound else {
                            log::info!("viewer writer stopped: outbound queue closed");
                            break;
                        };
                        let result = tokio::time::timeout(Duration::from_secs(10), async {
                            match outbound {
                                ViewerOutbound::Input(event) => {
                                    protocol::write_secure(
                                        &mut writer,
                                        &mut channel,
                                        &Message::Input { event },
                                    )
                                    .await
                                }
                                ViewerOutbound::Json(message) => {
                                    protocol::write_secure(&mut writer, &mut channel, &message).await
                                }
                            }
                        })
                        .await;

                        match result {
                            Ok(Ok(())) => {}
                            Ok(Err(err)) => {
                                log::warn!("viewer writer ended: {err}");
                                break;
                            }
                            Err(_) => {
                                log::warn!("viewer writer timed out");
                                break;
                            }
                        }
                    }
                }
            }

            // Wake the reader so a failed write tears down the session now
            // instead of waiting for the 15s liveness timeout.
            let _ = writer_stop_tx.send(true);
        });
    }

    {
        let reader_app = app.clone();
        let reader_id = id.clone();
        let mut reader_stop = stop_rx;
        let reader_out = out_tx.clone();
        let reader_stop_tx = stop_tx.clone();
        let reader_frame_tx = frame_tx.clone();

        tauri::async_runtime::spawn(async move {
            let mut reader = read_half;
            let mut channel = SecureChannel::new(viewer_to_host, host_to_viewer);
            let mut sequence = 0u64;
            let mut error: Option<String> = None;

            loop {
                if *reader_stop.borrow() {
                    break;
                }

                // Never poll this read with a short timeout and then restart
                // it: `read_exact` is not cancellation-safe, so a timeout in
                // the middle of a large video frame would desynchronize the
                // stream and drop the session. Only a terminal 15s stall
                // (host asleep or gone) cancels the read.
                let outcome = tokio::select! {
                    changed = reader_stop.changed() => {
                        let _ = changed;
                        break;
                    }
                    result = tokio::time::timeout(
                        Duration::from_secs(15),
                        protocol::read_secure(&mut reader, &mut channel),
                    ) => result,
                };

                match outcome {
                    Err(_) => {
                        log::warn!("viewer reader timed out: no data for 15s");
                        error = Some("连接超时：15 秒未收到主机数据".to_string());
                        break;
                    }
                    Ok(Err(err)) => {
                        log::warn!("viewer reader ended: {err}");
                        error = Some(err.to_string());
                        break;
                    }
                    Ok(Ok((kind, payload))) => {
                        if kind == protocol::KIND_VIDEO {
                            // Prefer the loopback binary WebSocket. Keep the
                            // Tauri event path as a fallback when the webview
                            // has not connected to the local stream yet.
                            if reader_frame_tx.receiver_count() > 0 {
                                let _ = reader_frame_tx.send(Bytes::from(payload));
                            } else {
                                sequence = sequence.wrapping_add(1);
                                let frame = FrameEvent {
                                    seq: sequence,
                                    data: STANDARD.encode(&payload),
                                };
                                let _ = reader_app.emit("viewer-frame", frame);
                            }
                            continue;
                        }

                        if kind != KIND_JSON {
                            continue;
                        }

                        let Ok(message) = serde_json::from_slice::<Message>(&payload) else {
                            continue;
                        };

                        match message {
                            Message::Pong { nonce } => {
                                let rtt = util::now_ms().saturating_sub(nonce);
                                let _ =
                                    reader_app.emit("viewer-latency", LatencyEvent { rtt_ms: rtt });
                            }
                            Message::Ping { nonce } => {
                                let _ = reader_out
                                    .try_send(ViewerOutbound::Json(Message::Pong { nonce }));
                            }
                            Message::VideoInfo {
                                width,
                                height,
                                monitor_name,
                            } => {
                                let _ = reader_app.emit(
                                    "viewer-video-info",
                                    VideoInfoEvent {
                                        width,
                                        height,
                                        monitor_name,
                                    },
                                );
                            }
                            Message::Bye { reason } => {
                                log::info!("host closed the session: {reason}");
                                error = Some(reason);
                                break;
                            }
                            Message::Error { message } => {
                                log::warn!("host reported an error: {message}");
                                error = Some(message);
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }

            let _ = reader_stop_tx.send(true);
            cleanup(&reader_app, &reader_id, error);
        });
    }

    Ok(ViewerHandle {
        id,
        info,
        stop_tx,
        out_tx,
        _stream: local_stream,
        _awake: awake,
    })
}

async fn read_plain(stream: &mut TcpStream, seconds: u64) -> Result<Message> {
    match tokio::time::timeout(
        Duration::from_secs(seconds),
        protocol::read_message_plain(stream),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => bail!("等待主机响应超时"),
    }
}

fn normalize_address(input: &str) -> Result<String> {
    let mut address = input.trim();
    if let Some(rest) = address.strip_prefix("http://") {
        address = rest;
    }
    let address = address.trim_end_matches('/');

    if address.is_empty() {
        bail!("请输入被控端地址");
    }

    if address.contains(':') && !address.contains(' ') {
        Ok(address.to_string())
    } else {
        Ok(format!("{address}:{DEFAULT_PORT}"))
    }
}

fn cleanup(app: &AppHandle, id: &str, error: Option<String>) {
    log::info!("viewer session {id} cleaned up (error: {error:?})");
    let state = app.state::<AppState>();
    let removed = {
        let mut guard = state.viewer.lock();
        let is_current = guard
            .as_ref()
            .map(|handle| handle.id == id)
            .unwrap_or(false);
        if is_current {
            guard.take();
        }
        is_current
    };

    if !removed {
        return;
    }

    let phase = if error.is_some() { "error" } else { "idle" };
    let _ = app.emit(
        "viewer-status",
        ConnectionState {
            phase: phase.to_string(),
            message: error.clone(),
            info: None,
        },
    );

    if let Some(err) = error {
        util::emit_notice(app, "error", format!("远程连接已断开：{err}"));
    }
}

pub fn mark_connected(app: &AppHandle, info: &ViewerInfo) {
    let _ = app.emit(
        "viewer-status",
        ConnectionState {
            phase: "connected".to_string(),
            message: None,
            info: Some(info.clone()),
        },
    );
}

pub fn viewer_connected(state: &AppState) -> Option<ViewerInfo> {
    let guard = state.viewer.lock();
    guard.as_ref().map(|handle| handle.info.clone())
}

pub fn current_state(state: &AppState) -> ConnectionState {
    match viewer_connected(state) {
        Some(info) => ConnectionState {
            phase: "connected".to_string(),
            message: None,
            info: Some(info),
        },
        None => ConnectionState::idle(),
    }
}

pub fn is_connected(state: &AppState) -> bool {
    state.viewer.lock().is_some()
}

pub fn disconnect(app: &AppHandle, state: &AppState) {
    let handle = state.viewer.lock().take();
    if let Some(handle) = handle {
        handle.stop();
    }
    let _ = app.emit("viewer-status", ConnectionState::idle());
}
