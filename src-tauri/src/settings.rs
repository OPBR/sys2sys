// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::util;

pub const DEFAULT_PORT: u16 = 45871;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct QualitySettings {
    pub fps: u32,
    pub max_width: u32,
    pub jpeg_quality: u8,
}

impl Default for QualitySettings {
    fn default() -> Self {
        Self {
            fps: 15,
            max_width: 1280,
            jpeg_quality: 65,
        }
    }
}

impl QualitySettings {
    pub fn normalized(mut self) -> Self {
        self.fps = self.fps.clamp(3, 30);
        self.max_width = self.max_width.clamp(640, 1920);
        self.jpeg_quality = self.jpeg_quality.clamp(30, 90);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub device_name: String,
    pub device_id: String,
    pub host_port: u16,
    pub quality: QualitySettings,
    pub preferred_monitor: Option<u32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            device_name: friendly_hostname(),
            device_id: Uuid::new_v4().to_string(),
            host_port: DEFAULT_PORT,
            quality: QualitySettings::default(),
            preferred_monitor: None,
        }
    }
}

fn friendly_hostname() -> String {
    let hostname = util::hostname();
    hostname
        .strip_suffix(".local")
        .unwrap_or(&hostname)
        .to_string()
}

impl Settings {
    pub fn load() -> Self {
        let path = config_path();
        match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
                Ok(settings) => settings.normalized(),
                Err(err) => {
                    log::warn!("ignoring invalid settings at {}: {err}", path.display());
                    Settings::default().normalized()
                }
            },
            Err(_) => {
                // Persist the generated device id on first launch so the
                // device keeps a stable identity across restarts.
                let settings = Settings::default().normalized();
                if let Err(err) = settings.save() {
                    log::warn!("failed to create default settings: {err}");
                }
                settings
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("无法创建配置目录 {}", parent.display()))?;
        }
        let temporary = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self)?;
        fs::write(&temporary, bytes)?;
        fs::rename(&temporary, &path)?;
        Ok(())
    }

    pub fn normalized(mut self) -> Self {
        self.quality = self.quality.normalized();

        self.device_name = self.device_name.trim().to_string();
        if self.device_name.is_empty() {
            self.device_name = friendly_hostname();
        }
        if self.device_name.chars().count() > 40 {
            self.device_name = self.device_name.chars().take(40).collect();
        }

        if self.host_port < 1024 {
            self.host_port = DEFAULT_PORT;
        }

        let id = self.device_id.trim();
        self.device_id = if id.len() >= 8 {
            id.to_string()
        } else {
            Uuid::new_v4().to_string()
        };

        self
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("sys2sys")
        .join("settings.json")
}
