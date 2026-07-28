#![allow(clippy::needless_pass_by_value)] // Tauri injects command arguments by value.

use odium_data::{Notification, Preferences};
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppHealth {
    app_name: &'static str,
    version: &'static str,
    security_boundary: &'static str,
    storage_backend: &'static str,
    recovered_operations: usize,
}

#[tauri::command]
pub fn health_check(state: State<'_, AppState>) -> AppHealth {
    AppHealth {
        app_name: "Odium Launcher",
        version: env!("CARGO_PKG_VERSION"),
        security_boundary: "rust-backend",
        storage_backend: "sqlite",
        recovered_operations: state.recovered_operations(),
    }
}

#[tauri::command]
pub fn get_preferences(state: State<'_, AppState>) -> Result<Preferences, String> {
    state
        .store()?
        .load_preferences()
        .map_err(|error| state.map_data_error(&error))
}

#[tauri::command]
pub fn save_preferences(
    state: State<'_, AppState>,
    preferences: Preferences,
) -> Result<(), String> {
    state
        .store()?
        .save_preferences(&preferences)
        .map_err(|error| state.map_data_error(&error))
}

#[tauri::command]
pub fn get_unread_notifications(state: State<'_, AppState>) -> Result<Vec<Notification>, String> {
    state
        .store()?
        .list_unread_notifications()
        .map_err(|error| state.map_data_error(&error))
}

#[tauri::command]
pub fn mark_notification_read(
    state: State<'_, AppState>,
    notification_id: i64,
) -> Result<(), String> {
    state
        .store()?
        .mark_notification_read(notification_id)
        .map_err(|error| state.map_data_error(&error))
}

#[tauri::command]
pub fn archive_notification(
    state: State<'_, AppState>,
    notification_id: i64,
) -> Result<(), String> {
    state
        .store()?
        .archive_notification(notification_id)
        .map_err(|error| state.map_data_error(&error))
}
