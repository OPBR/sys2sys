// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use parking_lot::{Mutex as PlMutex, RwLock};
use rand::{rngs::OsRng, RngCore};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use uuid::Uuid;

use crate::capture::{self, CaptureConfig, MonitorGeometry};
use crate::crypto::{self, HandshakeKeypair, SecureChannel};
use crate::discovery::SERVICE_TYPE;
use crate::input;
use crate::keepawake::AwakeGuard;
use crate::protocol::{self, InputEvent, Message, RemoteMonitor, KIND_JSON, PROTOCOL_VERSION};
use crate::settings::Settings;
use crate::util;

const MAX_AUTH_ATTEMPTS: u32 = 5;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostClient {
    pub id: String,
    pub device_name: String,
    pub addr: String,
    pub os: String,
    pub connected_at: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostStatus {
    pub running: bool,
    pub pin: Option<String>,
    pub port: u16,
    pub addresses: Vec<String>,
    pub device_name: String,
    pub monitor_id: Option<u32>,
    pub monitor_name: Option<String>,
    pub clients: Vec<HostClient>,
    pub error: Option<String>,
}

pub fn stopped_status(settings: &Settings) -> HostStatus {
    HostStatus {
        running: false,
        pin: None,
        port: settings.host_port,
        addresses: util::local_ipv4_addresses(),
        device_name: settings.device_name.clone(),
        monitor_id: settings.preferred_monitor,
        monitor_name: None,
        clients: Vec::new(),
        error: None,
    }
}

#[derive(Clone)]
struct HostContext {
    app: AppHandle,
    device_id: String,
    device_name: Arc<RwLock<String>>,
    pin: Arc<RwLock<String>>,
    clients: Arc<RwLock<Vec<HostClient>>>,
    monitor_id: Arc<RwLock<Option<u32>>>,
    monitor_name: Arc<RwLock<Option<String>>>,
    sessions: Arc<PlMutex<Vec<Arc<AtomicBool>>>>,
    active: Arc<AtomicBool>,
    failures: Arc<AtomicU32>,
    capture_config: Arc<RwLock<CaptureConfig>>,
    port: u16,
    addresses: Vec<String>,
    warning: Option<String>,
}

pub struct HostHandle {
    ctx: HostContext,
    stop_tx: watch::Sender<bool>,
    mdns: Option<ServiceDaemon>,
    _awake: AwakeGuard,
}

impl HostHandle {
    pub fn status(&self) -> HostStatus {
        status_from_context(&self.ctx)
    }

    pub fn set_monitor(&self, monitor_id: Option<u32>) {
        *self.ctx.monitor_id.write() = monitor_id;
        self.ctx.capture_config.write().monitor_id = monitor_id;

        let name = capture::list_monitors().ok().and_then(|monitors| {
            monitors
                .into_iter()
                .find(|monitor| match monitor_id {
                    Some(id) => monitor.id == id,
                    None => monitor.is_primary,
                })
                .map(|monitor| monitor.name)
        });
        *self.ctx.monitor_name.write() = name;
        emit_status(&self.ctx);
    }

    pub fn apply_settings(&self, settings: &Settings) {
        let name_changed = {
            let mut current = self.ctx.device_name.write();
            let changed = *current != settings.device_name;
            *current = settings.device_name.clone();
            changed
        };
        {
            let mut config = self.ctx.capture_config.write();
            config.fps = settings.quality.fps;
            config.max_width = settings.quality.max_width;
            config.jpeg_quality = settings.quality.jpeg_quality;
        }

        if name_changed {
            if let Some(daemon) = &self.mdns {
                if let Ok(service) =
                    build_service_info(settings, &self.ctx.addresses, self.ctx.port)
                {
                    if let Err(err) = daemon.register(service) {
                        log::warn!("failed to refresh mDNS service: {err}");
                    }
                }
            }
        }

        emit_status(&self.ctx);
    }

    pub fn stop(&self) {
        let _ = self.stop_tx.send(true);
        for session in self.ctx.sessions.lock().iter() {
            session.store(true, Ordering::SeqCst);
        }
        self.ctx.clients.write().clear();
        self.ctx.active.store(false, Ordering::SeqCst);
        if let Some(daemon) = &self.mdns {
            let _ = daemon.shutdown();
        }
    }
}

fn status_from_context(ctx: &HostContext) -> HostStatus {
    HostStatus {
        running: true,
        pin: Some(ctx.pin.read().clone()),
        port: ctx.port,
        addresses: ctx.addresses.clone(),
        device_name: ctx.device_name.read().clone(),
        monitor_id: *ctx.monitor_id.read(),
        monitor_name: ctx.monitor_name.read().clone(),
        clients: ctx.clients.read().clone(),
        error: ctx.warning.clone(),
    }
}

fn emit_status(ctx: &HostContext) {
    let _ = ctx.app.emit("host-status", status_from_context(ctx));
}

pub async fn start(app: AppHandle, settings: Settings) -> Result<HostHandle> {
    let listener = match TcpListener::bind(("0.0.0.0", settings.host_port)).await {
        Ok(listener) => listener,
        Err(first_error) => {
            log::warn!(
                "cannot bind port {} ({first_error}); falling back to an ephemeral port",
                settings.host_port
            );
            TcpListener::bind(("0.0.0.0", 0))
                .await
                .context("无法监听局域网端口")?
        }
    };

    let port = listener.local_addr()?.port();
    let addresses = util::local_ipv4_addresses();

    let pin = Arc::new(RwLock::new(crypto::random_pin()));
    let clients = Arc::new(RwLock::new(Vec::new()));
    let monitor_id = Arc::new(RwLock::new(settings.preferred_monitor));
    let monitor_name = Arc::new(RwLock::new(None));
    let sessions = Arc::new(PlMutex::new(Vec::new()));
    let active = Arc::new(AtomicBool::new(false));
    let failures = Arc::new(AtomicU32::new(0));
    let capture_config = Arc::new(RwLock::new(CaptureConfig {
        monitor_id: settings.preferred_monitor,
        fps: settings.quality.fps,
        max_width: settings.quality.max_width,
        jpeg_quality: settings.quality.jpeg_quality,
    }));
    let device_name = Arc::new(RwLock::new(settings.device_name.clone()));

    let (mdns, warning) = match register_mdns(&settings, &addresses, port) {
        Ok(daemon) => (Some(daemon), None),
        Err(err) => {
            log::warn!("mDNS registration failed: {err}");
            (
                None,
                Some(format!(
                    "mDNS 广播失败：{err}。仍可手动输入 IP 与端口连接。"
                )),
            )
        }
    };

    let ctx = HostContext {
        app: app.clone(),
        device_id: settings.device_id.clone(),
        device_name,
        pin,
        clients,
        monitor_id,
        monitor_name,
        sessions,
        active,
        failures,
        capture_config,
        port,
        addresses,
        warning,
    };

    let (stop_tx, stop_rx) = watch::channel(false);
    let accept_ctx = ctx.clone();
    tauri::async_runtime::spawn(accept_loop(listener, stop_rx, accept_ctx));

    let handle = HostHandle {
        ctx,
        stop_tx,
        mdns,
        // The host display must stay awake or capture returns a locked/black
        // frame, and the whole machine may suspend mid-session.
        _awake: AwakeGuard::acquire("screen sharing is active"),
    };
    let _ = app.emit("host-status", handle.status());
    Ok(handle)
}

async fn accept_loop(listener: TcpListener, mut stop_rx: watch::Receiver<bool>, ctx: HostContext) {
    loop {
        tokio::select! {
            changed = stop_rx.changed() => {
                if changed.is_err() || *stop_rx.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, addr)) => {
                        if ctx.active.swap(true, Ordering::SeqCst) {
                            tauri::async_runtime::spawn(async move {
                                let _ = reject_busy(stream).await;
                            });
                            continue;
                        }

                        let session_ctx = ctx.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Err(err) = handle_client(stream, addr, session_ctx.clone()).await {
                                log::info!("host session ended: {err}");
                            }
                        });
                    }
                    Err(err) => {
                        log::warn!("accept failed: {err}");
                        tokio::time::sleep(Duration::from_millis(300)).await;
                    }
                }
            }
        }
    }
    log::info!("host accept loop stopped");
}

async fn reject_busy(mut stream: TcpStream) -> Result<()> {
    protocol::write_message_plain(
        &mut stream,
        &Message::Error {
            message: "主机正忙：已有一台控制端连接".to_string(),
        },
    )
    .await
}

/// Releases the host's single-session slot and removes the client from the UI
/// even if the session task panics. Without this, one panic could leave
/// `active` set and make every later connection fail with "host busy".
struct SessionGuard {
    ctx: HostContext,
    session_id: String,
    stop: Arc<AtomicBool>,
}

impl Drop for SessionGuard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.ctx
            .sessions
            .lock()
            .retain(|flag| !Arc::ptr_eq(flag, &self.stop));
        self.ctx
            .clients
            .write()
            .retain(|client| client.id != self.session_id);
        self.ctx.active.store(false, Ordering::SeqCst);
        emit_status(&self.ctx);
    }
}

async fn handle_client(stream: TcpStream, addr: SocketAddr, ctx: HostContext) -> Result<()> {
    let session_id = Uuid::new_v4().to_string();
    let session_stop = Arc::new(AtomicBool::new(false));
    ctx.sessions.lock().push(session_stop.clone());
    let _guard = SessionGuard {
        ctx: ctx.clone(),
        session_id: session_id.clone(),
        stop: session_stop.clone(),
    };

    run_session(stream, addr, &ctx, &session_id, &session_stop).await
}

async fn run_session(
    mut stream: TcpStream,
    addr: SocketAddr,
    ctx: &HostContext,
    session_id: &str,
    session_stop: &Arc<AtomicBool>,
) -> Result<()> {
    stream.set_nodelay(true).ok();

    let host_keys = HandshakeKeypair::generate();
    let host_public = host_keys.public;
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);

    let monitors = capture::list_monitors().unwrap_or_default();
    let selected = *ctx.monitor_id.read();
    let selected_monitor = monitors.iter().find(|monitor| match selected {
        Some(id) => monitor.id == id,
        None => monitor.is_primary,
    });

    if let Some(monitor) = selected_monitor {
        *ctx.monitor_name.write() = Some(monitor.name.clone());
    }

    let remote_monitors: Vec<RemoteMonitor> = monitors.iter().map(remote_monitor).collect();
    let hello = Message::ServerHello {
        version: PROTOCOL_VERSION.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        device_name: ctx.device_name.read().clone(),
        device_id: ctx.device_id.clone(),
        os: util::current_os().to_string(),
        public_key: crypto::encode_public(&host_public),
        salt: STANDARD.encode(salt),
        monitors: remote_monitors,
        monitor_id: selected,
    };
    protocol::write_message_plain(&mut stream, &hello).await?;

    let auth = match tokio::time::timeout(
        Duration::from_secs(10),
        protocol::read_message_plain(&mut stream),
    )
    .await
    {
        Ok(result) => result.context("读取认证消息失败")?,
        Err(_) => {
            let _ = protocol::write_message_plain(
                &mut stream,
                &Message::AuthErr {
                    message: "认证超时".to_string(),
                },
            )
            .await;
            bail!("认证超时");
        }
    };

    let Message::Auth {
        device_name: viewer_name,
        device_id: _viewer_id,
        os: viewer_os,
        public_key,
        proof,
        ..
    } = auth
    else {
        let _ = protocol::write_message_plain(
            &mut stream,
            &Message::AuthErr {
                message: "协议错误：缺少认证消息".to_string(),
            },
        )
        .await;
        bail!("客户端未发送认证消息");
    };

    let viewer_public = crypto::decode_key(&public_key)?;
    let pin = ctx.pin.read().clone();
    let expected = crypto::auth_proof(&pin, &salt, &host_public, &viewer_public);
    let received = crypto::decode_proof(&proof).unwrap_or([0u8; 32]);

    if !util::ct_eq(&expected, &received) {
        let attempts = ctx.failures.fetch_add(1, Ordering::SeqCst) + 1;
        log::warn!("authentication failed from {addr} (attempt {attempts})");

        if attempts >= MAX_AUTH_ATTEMPTS {
            let new_pin = crypto::random_pin();
            *ctx.pin.write() = new_pin;
            ctx.failures.store(0, Ordering::SeqCst);
            util::emit_notice(&ctx.app, "warning", "连续多次 PIN 错误，已自动更换配对 PIN");
            emit_status(ctx);
        }

        tokio::time::sleep(Duration::from_millis(250)).await;
        let _ = protocol::write_message_plain(
            &mut stream,
            &Message::AuthErr {
                message: "PIN 不正确".to_string(),
            },
        )
        .await;
        bail!("PIN 不正确");
    }

    ctx.failures.store(0, Ordering::SeqCst);

    let ok_proof = crypto::auth_ok_proof(&pin, &salt, &host_public, &viewer_public);
    protocol::write_message_plain(
        &mut stream,
        &Message::AuthOk {
            proof: STANDARD.encode(ok_proof),
        },
    )
    .await?;

    let shared = host_keys.shared(&viewer_public)?;
    let (host_to_viewer, viewer_to_host) =
        crypto::derive_session_keys(&shared, &salt, &host_public, &viewer_public);

    {
        let mut clients = ctx.clients.write();
        clients.clear();
        clients.push(HostClient {
            id: session_id.to_string(),
            device_name: viewer_name,
            addr: addr.ip().to_string(),
            os: viewer_os,
            connected_at: util::now_ms(),
        });
    }
    emit_status(ctx);
    util::emit_notice(&ctx.app, "info", format!("{addr} 已连接，正在共享画面"));

    let geometry: Arc<RwLock<Option<MonitorGeometry>>> = Arc::new(RwLock::new(None));
    let (input_tx, input_rx) = std::sync::mpsc::channel::<InputEvent>();
    input::spawn(
        ctx.app.clone(),
        geometry.clone(),
        input_rx,
        session_stop.clone(),
    );

    // Keep at most two encoded frames queued. A deeper queue hides network
    // backpressure but adds hundreds of milliseconds of latency; dropping
    // older video frames is the right trade-off for interactive control.
    let (out_tx, out_rx) = mpsc::channel::<Outbound>(2);
    let (read_half, write_half) = stream.into_split();

    {
        let writer_stop = session_stop.clone();
        tauri::async_runtime::spawn(async move {
            let mut channel = SecureChannel::new(host_to_viewer, viewer_to_host);
            write_loop(write_half, out_rx, &mut channel, writer_stop).await;
        });
    }

    {
        let capture_config = ctx.capture_config.clone();
        let capture_geometry = geometry;
        let capture_stop = session_stop.clone();
        let capture_out = out_tx.clone();
        let capture_monitor_name = ctx.monitor_name.clone();

        let capture_stop_for_panic = capture_stop.clone();
        let spawned = std::thread::Builder::new()
            .name("sys2sys-capture".to_string())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut last_info: Option<(u32, u32, String)> = None;

                    capture::run_capture(
                        capture_config,
                        capture_geometry,
                        capture_stop,
                        move |frame| {
                            let info = (frame.width, frame.height, frame.monitor_name.clone());
                            if last_info.as_ref() != Some(&info) {
                                let sent = capture_out
                                    .try_send(Outbound::Json(Message::VideoInfo {
                                        width: frame.width,
                                        height: frame.height,
                                        monitor_name: frame.monitor_name.clone(),
                                    }))
                                    .is_ok();
                                if sent {
                                    last_info = Some(info);
                                }
                            }

                            *capture_monitor_name.write() = Some(frame.monitor_name.clone());
                            let _ = capture_out.try_send(Outbound::Video(frame.bytes));
                        },
                    );
                }));

                if result.is_err() {
                    log::error!("capture thread panicked; ending the session");
                    capture_stop_for_panic.store(true, Ordering::SeqCst);
                }
            });

        if let Err(err) = spawned {
            log::error!("failed to spawn capture thread: {err}");
            util::emit_notice(&ctx.app, "error", "无法启动屏幕采集线程");
        }
    }

    let reader_stop = session_stop.clone();
    let reader_out = out_tx.clone();
    let reader = tauri::async_runtime::spawn(async move {
        let mut reader = read_half;
        let mut channel = SecureChannel::new(host_to_viewer, viewer_to_host);
        let mut last_read = Instant::now();

        loop {
            if reader_stop.load(Ordering::SeqCst) {
                break;
            }

            // Poll the stop flag without ever cancelling a partially read
            // frame. `read_exact` is not cancellation-safe: restarting it after
            // a timeout loses the bytes already consumed and desynchronizes the
            // framing, which shows up as random mid-session disconnects.
            let read = protocol::read_secure(&mut reader, &mut channel);
            tokio::pin!(read);

            let outcome = loop {
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_millis(250)) => {
                        if reader_stop.load(Ordering::SeqCst) {
                            break None;
                        }
                        if last_read.elapsed() > Duration::from_secs(15) {
                            log::warn!("host reader timed out: no data for 15s");
                            break None;
                        }
                    }
                    result = &mut read => break Some(result),
                }
            };

            let Some(result) = outcome else {
                break;
            };

            match result {
                Err(err) => {
                    log::info!("host reader ended: {err}");
                    break;
                }
                Ok((kind, payload)) => {
                    last_read = Instant::now();

                    if kind != KIND_JSON {
                        continue;
                    }
                    let Ok(message) = serde_json::from_slice::<Message>(&payload) else {
                        continue;
                    };

                    match message {
                        Message::Input { event } => {
                            if input_tx.send(event).is_err() {
                                break;
                            }
                        }
                        Message::Ping { nonce } => {
                            // Control replies must not be starved by a full
                            // video queue; wait briefly instead of dropping.
                            let _ = tokio::time::timeout(
                                Duration::from_millis(500),
                                reader_out.send(Outbound::Json(Message::Pong { nonce })),
                            )
                            .await;
                        }
                        Message::Bye { reason } => {
                            log::info!("host received bye from viewer: {reason}");
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        reader_stop.store(true, Ordering::SeqCst);
    });

    let _ = reader.await;
    Ok(())
}

async fn write_loop<W>(
    mut writer: W,
    mut rx: mpsc::Receiver<Outbound>,
    channel: &mut SecureChannel,
    stop: Arc<AtomicBool>,
) where
    W: tokio::io::AsyncWrite + Unpin,
{
    loop {
        let Some(outbound) = rx.recv().await else {
            log::info!("host writer stopped: outbound queue closed");
            break;
        };
        if stop.load(Ordering::SeqCst) {
            break;
        }

        let result = tokio::time::timeout(Duration::from_secs(10), async {
            match outbound {
                Outbound::Json(message) => {
                    protocol::write_secure(&mut writer, channel, &message).await
                }
                Outbound::Video(jpeg) => {
                    protocol::write_secure_video(&mut writer, channel, &jpeg).await
                }
            }
        })
        .await;

        match result {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                log::warn!("host writer ended: {err}");
                break;
            }
            Err(_) => {
                log::warn!("host writer timed out after 10s");
                break;
            }
        }
    }
    stop.store(true, Ordering::SeqCst);
}

enum Outbound {
    Json(Message),
    Video(Vec<u8>),
}

fn remote_monitor(monitor: &capture::MonitorInfo) -> RemoteMonitor {
    RemoteMonitor {
        id: monitor.id,
        name: monitor.name.clone(),
        x: monitor.x,
        y: monitor.y,
        width: monitor.width,
        height: monitor.height,
        scale_factor: monitor.scale_factor,
        is_primary: monitor.is_primary,
    }
}

fn register_mdns(settings: &Settings, addresses: &[String], port: u16) -> Result<ServiceDaemon> {
    let daemon = ServiceDaemon::new().map_err(|err| anyhow!("无法启动 mDNS：{err}"))?;
    let service = build_service_info(settings, addresses, port)?;
    daemon
        .register(service)
        .map_err(|err| anyhow!("注册 mDNS 服务失败：{err}"))?;
    Ok(daemon)
}

fn build_service_info(settings: &Settings, addresses: &[String], port: u16) -> Result<ServiceInfo> {
    let short_id: String = settings.device_id.chars().take(8).collect();
    let instance = format!("Sys2Sys-{short_id}");
    let host_name = format!("{}.local.", sanitize_hostname(&util::hostname()));

    let mut properties = HashMap::new();
    properties.insert("id".to_string(), settings.device_id.clone());
    properties.insert("name".to_string(), settings.device_name.clone());
    properties.insert("os".to_string(), util::current_os().to_string());
    properties.insert("version".to_string(), env!("CARGO_PKG_VERSION").to_string());

    let ips: Vec<IpAddr> = addresses
        .iter()
        .filter_map(|address| address.parse::<IpAddr>().ok())
        .collect();

    let service = if ips.is_empty() {
        ServiceInfo::new(SERVICE_TYPE, &instance, &host_name, (), port, properties)?
    } else {
        ServiceInfo::new(
            SERVICE_TYPE,
            &instance,
            &host_name,
            ips.as_slice(),
            port,
            properties,
        )?
    };

    Ok(service.enable_addr_auto())
}

fn sanitize_hostname(name: &str) -> String {
    let mut sanitized: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();

    while sanitized.contains("--") {
        sanitized = sanitized.replace("--", "-");
    }
    sanitized = sanitized.trim_matches('-').to_string();
    if sanitized.is_empty() {
        sanitized = "sys2sys-host".to_string();
    }
    sanitized.truncate(50);
    sanitized
}
