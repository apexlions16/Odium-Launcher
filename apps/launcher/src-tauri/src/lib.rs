use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppHealth {
    app_name: &'static str,
    version: &'static str,
    security_boundary: &'static str,
}

#[tauri::command]
fn health_check() -> AppHealth {
    AppHealth {
        app_name: "Odium Launcher",
        version: env!("CARGO_PKG_VERSION"),
        security_boundary: "rust-backend",
    }
}

/// Starts the Tauri application and registers the deliberately narrow IPC surface.
///
/// # Errors
///
/// Returns a Tauri runtime error when the desktop application cannot be created
/// or its event loop cannot be started.
pub fn run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![health_check])
        .run(tauri::generate_context!())
}
