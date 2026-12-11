// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::atomic::AtomicBool;

use parking_lot::{Mutex, RwLock};

use crate::discovery::DiscoveryHandle;
use crate::host::HostHandle;
use crate::settings::Settings;
use crate::viewer::ViewerHandle;

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub host: Mutex<Option<HostHandle>>,
    pub viewer: Mutex<Option<ViewerHandle>>,
    pub discovery: Mutex<Option<DiscoveryHandle>>,
    pub viewer_connecting: AtomicBool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            settings: RwLock::new(Settings::load()),
            host: Mutex::new(None),
            viewer: Mutex::new(None),
            discovery: Mutex::new(None),
            viewer_connecting: AtomicBool::new(false),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
