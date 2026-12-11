// SPDX-License-Identifier: MIT OR Apache-2.0

// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sys2sys_lib::run()
}
