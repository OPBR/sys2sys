// SPDX-License-Identifier: MIT OR Apache-2.0

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio_tungstenite::tungstenite::{Bytes, Message};

/// A loopback-only WebSocket that carries binary JPEG frames to the viewer
/// webview. This avoids base64 + JSON serialization through Tauri events.
///
/// The Tauri event path is kept as a fallback in `viewer.rs`; it is only used
/// when no local WebSocket client is connected.
pub struct LocalStream {
    pub port: u16,
    tx: broadcast::Sender<Bytes>,
    task: tauri::async_runtime::JoinHandle<()>,
}

impl LocalStream {
    pub async fn start() -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .context("无法启动本地视频流")?;
        let port = listener.local_addr()?.port();
        let (tx, _) = broadcast::channel::<Bytes>(4);
        let accept_tx = tx.clone();

        let task = tauri::async_runtime::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    continue;
                };
                let mut frames = accept_tx.subscribe();

                tauri::async_runtime::spawn(async move {
                    let Ok(websocket) = tokio_tungstenite::accept_async(stream).await else {
                        return;
                    };
                    log::info!("local video stream client connected");
                    let (mut sink, mut source) = websocket.split();

                    loop {
                        tokio::select! {
                            frame = frames.recv() => match frame {
                                Ok(jpeg) => {
                                    // `Bytes` clones are reference-counted, so
                                    // this does not copy the JPEG payload.
                                    if sink.send(Message::binary(jpeg)).await.is_err() {
                                        break;
                                    }
                                }
                                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                                Err(_) => break,
                            },
                            incoming = source.next() => match incoming {
                                Some(Ok(Message::Close(_))) | None => break,
                                Some(Err(_)) => break,
                                _ => {}
                            }
                        }
                    }
                    log::info!("local video stream client disconnected");
                });
            }
        });

        Ok(Self { port, tx, task })
    }

    pub fn sender(&self) -> broadcast::Sender<Bytes> {
        self.tx.clone()
    }
}

impl Drop for LocalStream {
    fn drop(&mut self) {
        self.task.abort();
    }
}
