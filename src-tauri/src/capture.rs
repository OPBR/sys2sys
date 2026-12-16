// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use fast_image_resize::images::{Image as ResizeImage, ImageRef};
use fast_image_resize::{FilterType as ResizeFilter, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType};
use parking_lot::RwLock;
use serde::Serialize;
use xcap::Monitor;

/// Geometry in the same coordinate space enigo expects for absolute moves.
#[derive(Debug, Clone, Copy)]
pub struct MonitorGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct CaptureConfig {
    pub monitor_id: Option<u32>,
    pub fps: u32,
    pub max_width: u32,
    pub jpeg_quality: u8,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            monitor_id: None,
            fps: 15,
            max_width: 1920,
            jpeg_quality: 75,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub is_primary: bool,
}

pub struct EncodedFrame {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub monitor_name: String,
}

pub fn list_monitors() -> Result<Vec<MonitorInfo>> {
    let monitors = Monitor::all().map_err(|err| anyhow!("无法枚举显示器：{err}"))?;
    let mut result = Vec::with_capacity(monitors.len());

    for monitor in monitors {
        let id = monitor
            .id()
            .map_err(|err| anyhow!("无法读取显示器 ID：{err}"))?;
        result.push(MonitorInfo {
            id,
            name: monitor.name().unwrap_or_else(|_| format!("显示器 {id}")),
            x: monitor.x().unwrap_or(0),
            y: monitor.y().unwrap_or(0),
            width: monitor.width().unwrap_or(0),
            height: monitor.height().unwrap_or(0),
            scale_factor: monitor.scale_factor().unwrap_or(1.0),
            is_primary: monitor.is_primary().unwrap_or(false),
        });
    }

    result.sort_by_key(|monitor| !monitor.is_primary);
    Ok(result)
}

fn find_monitor(desired: Option<u32>) -> Result<(u32, Monitor)> {
    let monitors = Monitor::all().map_err(|err| anyhow!("无法枚举显示器：{err}"))?;
    let mut primary = None;

    for monitor in monitors {
        let id = monitor
            .id()
            .map_err(|err| anyhow!("无法读取显示器 ID：{err}"))?;
        if Some(id) == desired {
            return Ok((id, monitor));
        }
        if primary.is_none() && monitor.is_primary().unwrap_or(false) {
            primary = Some((id, monitor));
        }
    }

    primary.ok_or_else(|| anyhow!("没有可用的显示器"))
}

/// Capture loop. Runs on a dedicated blocking thread and invokes `on_frame`
/// with an encoded JPEG for each frame. Only the newest frame matters, so the
/// caller is expected to drop frames if its outbound queue is full.
pub fn run_capture<F>(
    config: Arc<RwLock<CaptureConfig>>,
    geometry: Arc<RwLock<Option<MonitorGeometry>>>,
    stop: Arc<AtomicBool>,
    mut on_frame: F,
) where
    F: FnMut(EncodedFrame),
{
    let mut current: Option<(u32, Monitor)> = None;
    let mut cached_for: Option<Option<u32>> = None;
    let mut last_error: Option<String> = None;
    let mut resizer = Resizer::new();

    while !stop.load(Ordering::SeqCst) {
        let started = Instant::now();
        let cfg = *config.read();
        let frame_interval = Duration::from_millis((1000u64 / u64::from(cfg.fps.max(1))).max(20));

        if cached_for != Some(cfg.monitor_id) {
            match find_monitor(cfg.monitor_id) {
                Ok((id, monitor)) => {
                    current = Some((id, monitor));
                    cached_for = Some(cfg.monitor_id);
                    last_error = None;
                }
                Err(err) => {
                    let message = err.to_string();
                    if last_error.as_deref() != Some(message.as_str()) {
                        log::warn!("capture monitor lookup failed: {message}");
                        last_error = Some(message);
                    }
                    std::thread::sleep(Duration::from_millis(700));
                    continue;
                }
            }
        }

        let capture_result = {
            let Some((_id, monitor)) = current.as_ref() else {
                std::thread::sleep(Duration::from_millis(300));
                continue;
            };

            monitor.capture_image().map(|image| {
                let monitor_name = monitor
                    .name()
                    .unwrap_or_else(|_| format!("显示器 {}", monitor.id().unwrap_or(0)));
                let monitor_geometry = MonitorGeometry {
                    x: monitor.x().unwrap_or(0),
                    y: monitor.y().unwrap_or(0),
                    width: monitor.width().unwrap_or_else(|_| image.width()),
                    height: monitor.height().unwrap_or_else(|_| image.height()),
                };
                (image, monitor_name, monitor_geometry)
            })
        };

        let (image, monitor_name, monitor_geometry) = match capture_result {
            Ok(value) => value,
            Err(err) => {
                let message = err.to_string();
                if last_error.as_deref() != Some(message.as_str()) {
                    log::warn!("screen capture failed: {message}");
                    last_error = Some(message);
                }
                current = None;
                cached_for = None;
                std::thread::sleep(Duration::from_millis(600));
                continue;
            }
        };

        last_error = None;
        *geometry.write() = Some(monitor_geometry);

        let source_width = image.width().max(1);
        let source_height = image.height().max(1);
        let target_width = cfg.max_width.clamp(320, 2560).min(source_width);

        let (out_width, out_height) = if target_width < source_width {
            let scale = target_width as f32 / source_width as f32;
            (
                target_width.max(2),
                ((source_height as f32 * scale).round() as u32).max(2),
            )
        } else {
            (source_width, source_height)
        };

        let encode_result: Result<(Vec<u8>, u32, u32)> = (|| {
            let source_rgb = DynamicImage::ImageRgba8(image).to_rgb8();
            let mut bytes = Vec::with_capacity(96 * 1024);
            let mut encoder =
                JpegEncoder::new_with_quality(&mut bytes, cfg.jpeg_quality.clamp(30, 90));

            if (out_width, out_height) != (source_width, source_height) {
                // `image`'s Lanczos3 is scalar and takes >100 ms for a 2560px
                // Retina frame on an M1. fast_image_resize uses SIMD and runs
                // the same filter an order of magnitude faster.
                let src_view = ImageRef::new(
                    source_width,
                    source_height,
                    source_rgb.as_raw(),
                    PixelType::U8x3,
                )
                .map_err(|err| anyhow!("无法准备缩放源：{err}"))?;
                let mut dst = ResizeImage::new(out_width, out_height, PixelType::U8x3);
                resizer
                    .resize(
                        &src_view,
                        &mut dst,
                        &ResizeOptions::new()
                            .resize_alg(ResizeAlg::Convolution(ResizeFilter::Lanczos3)),
                    )
                    .map_err(|err| anyhow!("缩放失败：{err}"))?;
                encoder.encode(dst.buffer(), out_width, out_height, ExtendedColorType::Rgb8)?;
            } else {
                encoder.encode(
                    source_rgb.as_raw(),
                    source_width,
                    source_height,
                    ExtendedColorType::Rgb8,
                )?;
            }

            Ok((bytes, out_width, out_height))
        })();

        let (bytes, out_width, out_height) = match encode_result {
            Ok(value) => value,
            Err(err) => {
                log::warn!("JPEG encoding failed: {err}");
                continue;
            }
        };

        on_frame(EncodedFrame {
            bytes,
            width: out_width,
            height: out_height,
            monitor_name,
        });

        let elapsed = started.elapsed();
        if elapsed < frame_interval {
            std::thread::sleep(frame_interval - elapsed);
        }
    }
}
