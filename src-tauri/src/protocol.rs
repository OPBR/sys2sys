// SPDX-License-Identifier: MIT OR Apache-2.0

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::crypto::SecureChannel;

pub const PROTOCOL_VERSION: &str = "1";
pub const KIND_JSON: u8 = 1;
pub const KIND_VIDEO: u8 = 2;
pub const MAX_FRAME_LEN: u32 = 32 * 1024 * 1024;

pub async fn write_frame<W>(writer: &mut W, kind: u8, payload: &[u8]) -> Result<()>
where
    W: AsyncWrite + Unpin,
{
    let length = payload
        .len()
        .checked_add(1)
        .ok_or_else(|| anyhow::anyhow!("frame too large"))?;
    if length > MAX_FRAME_LEN as usize {
        bail!("frame exceeds the maximum size");
    }

    writer.write_all(&(length as u32).to_be_bytes()).await?;
    writer.write_all(&[kind]).await?;
    writer.write_all(payload).await?;
    writer.flush().await?;
    Ok(())
}

pub async fn read_frame<R>(reader: &mut R) -> Result<(u8, Vec<u8>)>
where
    R: AsyncRead + Unpin,
{
    let mut header = [0u8; 4];
    reader.read_exact(&mut header).await?;
    let length = u32::from_be_bytes(header);
    if length == 0 || length > MAX_FRAME_LEN {
        bail!("invalid frame length {length}");
    }

    let mut kind = [0u8; 1];
    reader.read_exact(&mut kind).await?;

    let mut payload = vec![0u8; (length - 1) as usize];
    reader.read_exact(&mut payload).await?;
    Ok((kind[0], payload))
}

pub async fn write_message_plain<W>(writer: &mut W, message: &Message) -> Result<()>
where
    W: AsyncWrite + Unpin,
{
    let bytes = serde_json::to_vec(message)?;
    write_frame(writer, KIND_JSON, &bytes).await
}

pub async fn read_message_plain<R>(reader: &mut R) -> Result<Message>
where
    R: AsyncRead + Unpin,
{
    let (kind, payload) = read_frame(reader).await?;
    if kind != KIND_JSON {
        bail!("expected a JSON control frame");
    }
    Ok(serde_json::from_slice(&payload)?)
}

pub async fn write_secure<W>(
    writer: &mut W,
    channel: &mut SecureChannel,
    message: &Message,
) -> Result<()>
where
    W: AsyncWrite + Unpin,
{
    let bytes = serde_json::to_vec(message)?;
    let ciphertext = channel.seal(KIND_JSON, &bytes)?;
    write_frame(writer, KIND_JSON, &ciphertext).await
}

pub async fn write_secure_video<W>(
    writer: &mut W,
    channel: &mut SecureChannel,
    jpeg: &[u8],
) -> Result<()>
where
    W: AsyncWrite + Unpin,
{
    let ciphertext = channel.seal(KIND_VIDEO, jpeg)?;
    write_frame(writer, KIND_VIDEO, &ciphertext).await
}

pub async fn read_secure<R>(reader: &mut R, channel: &mut SecureChannel) -> Result<(u8, Vec<u8>)>
where
    R: AsyncRead + Unpin,
{
    let (kind, ciphertext) = read_frame(reader).await?;
    let plaintext = channel.open(kind, &ciphertext)?;
    Ok((kind, plaintext))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteMonitor {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InputEvent {
    MouseMove {
        x: f32,
        y: f32,
    },
    MouseButton {
        button: u8,
        pressed: bool,
    },
    Wheel {
        dx: f32,
        dy: f32,
    },
    Key {
        code: String,
        key: String,
        pressed: bool,
        modifiers: u8,
    },
    KeyReleaseAll,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    ServerHello {
        version: String,
        app_version: String,
        device_name: String,
        device_id: String,
        os: String,
        public_key: String,
        salt: String,
        monitors: Vec<RemoteMonitor>,
        monitor_id: Option<u32>,
    },
    Auth {
        version: String,
        app_version: String,
        device_name: String,
        device_id: String,
        os: String,
        public_key: String,
        proof: String,
    },
    AuthOk {
        proof: String,
    },
    AuthErr {
        message: String,
    },
    VideoInfo {
        width: u32,
        height: u32,
        monitor_name: String,
    },
    Input {
        event: InputEvent,
    },
    Ping {
        nonce: u64,
    },
    Pong {
        nonce: u64,
    },
    Clipboard {
        text: String,
    },
    Bye {
        reason: String,
    },
    Error {
        message: String,
    },
}
