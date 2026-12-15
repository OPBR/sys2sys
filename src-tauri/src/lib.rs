// SPDX-License-Identifier: MIT OR Apache-2.0

mod capture;
mod commands;
mod crypto;
mod discovery;
mod host;
mod input;
mod keepawake;
mod local_stream;
mod permissions;
mod protocol;
mod settings;
mod state;
mod util;
mod viewer;

use tauri::Manager;

use state::AppState;

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .manage(AppState::new())
        .setup(|app| {
            let state = app.state::<AppState>();
            let settings = state.settings.read().clone();
            log::info!(
                "Sys2Sys {} starting on {} (device {})",
                env!("CARGO_PKG_VERSION"),
                util::current_os(),
                settings.device_id
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_settings,
            commands::update_settings,
            commands::list_monitors,
            commands::check_permissions,
            commands::open_permission_settings,
            commands::request_screen_permission,
            commands::reset_permissions,
            commands::get_host_status,
            commands::start_host,
            commands::stop_host,
            commands::set_host_monitor,
            commands::start_discovery,
            commands::stop_discovery,
            commands::get_viewer_state,
            commands::connect_to_host,
            commands::disconnect_viewer,
            commands::viewer_send_input,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sys2Sys");
}
