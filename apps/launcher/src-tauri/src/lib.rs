mod commands;
mod lifecycle;
mod native_i18n;
mod state;

use tauri_plugin_opener::OpenerExt;

#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // Tauri injects AppHandle command arguments by value.
fn open_trusted_external_url(app: tauri::AppHandle, url: String) -> Result<(), &'static str> {
    if !odium_security::is_trusted_external_url(&url) {
        return Err("ODIUM-LINK-009");
    }

    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|_| "ODIUM-LINK-010")
}

/// Starts the Tauri application and registers the deliberately narrow IPC surface.
///
/// # Errors
///
/// Returns a Tauri runtime error when the desktop application cannot be created
/// or its event loop cannot be started.
pub fn run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            lifecycle::show_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(lifecycle::setup)
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                lifecycle::handle_close_requested(window, api);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::health_check,
            commands::get_preferences,
            commands::save_preferences,
            commands::get_unread_notifications,
            commands::mark_notification_read,
            commands::archive_notification,
            commands::get_detectable_games,
            commands::get_detected_games,
            commands::scan_games,
            commands::add_manual_game,
            open_trusted_external_url,
        ])
        .run(tauri::generate_context!())
}
