use serde::Serialize;
use tauri_plugin_opener::OpenerExt;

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
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            health_check,
            open_trusted_external_url
        ])
        .run(tauri::generate_context!())
}
