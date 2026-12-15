// SPDX-License-Identifier: MIT OR Apache-2.0

use anyhow::Result;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionState {
    pub platform: String,
    pub accessibility: bool,
    pub screen_recording: bool,
}

#[cfg(target_os = "macos")]
mod platform {
    use super::PermissionState;
    use anyhow::{anyhow, Result};
    use std::process::Command;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
    }

    pub fn state() -> PermissionState {
        PermissionState {
            platform: "macos".to_string(),
            accessibility: unsafe { AXIsProcessTrusted() },
            screen_recording: unsafe { CGPreflightScreenCaptureAccess() },
        }
    }

    pub fn open_settings(kind: &str) -> Result<()> {
        let url = match kind {
            "accessibility" => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
            }
            "screen_recording" => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
            }
            other => return Err(anyhow!("未知的权限类型：{other}")),
        };

        let status = Command::new("open")
            .arg(url)
            .status()
            .map_err(|err| anyhow!("无法打开系统设置：{err}"))?;
        if !status.success() {
            return Err(anyhow!("系统设置未能打开"));
        }
        Ok(())
    }

    pub fn request_screen_access() -> bool {
        unsafe { CGRequestScreenCaptureAccess() }
    }

    /// Clears this app's Screen Recording and Accessibility decisions so a
    /// stale code requirement from an ad-hoc build cannot mask a new grant.
    pub fn reset(identifier: &str) -> Result<()> {
        for service in ["ScreenCapture", "Accessibility"] {
            let status = Command::new("/usr/bin/tccutil")
                .args(["reset", service, identifier])
                .status()
                .map_err(|err| anyhow!("无法执行 tccutil：{err}"))?;
            if !status.success() {
                return Err(anyhow!("重置 {service} 权限失败"));
            }
        }
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::PermissionState;
    use anyhow::Result;

    pub fn state() -> PermissionState {
        PermissionState {
            platform: crate::util::current_os().to_string(),
            accessibility: true,
            screen_recording: true,
        }
    }

    pub fn open_settings(_kind: &str) -> Result<()> {
        Ok(())
    }

    pub fn request_screen_access() -> bool {
        true
    }

    pub fn reset(_identifier: &str) -> Result<()> {
        Ok(())
    }
}

pub fn current() -> PermissionState {
    platform::state()
}

pub fn open_settings(kind: &str) -> Result<()> {
    platform::open_settings(kind)
}

pub fn request_screen_access() -> bool {
    platform::request_screen_access()
}

pub fn reset(identifier: &str) -> Result<()> {
    platform::reset(identifier)
}
