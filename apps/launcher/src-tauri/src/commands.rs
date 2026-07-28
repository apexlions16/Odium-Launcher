#![allow(clippy::needless_pass_by_value)] // Tauri injects command arguments by value.

use odium_core::OperationKind;
use odium_data::{Notification, OperationStatus, Preferences};
use odium_game_detection::{
    DetectedGame, GameStore, ScanReport, builtin_supported_games, scan_system, validate_manual_path,
};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectableGame {
    project_id: String,
    display_name: String,
}

#[tauri::command]
pub fn get_detectable_games() -> Vec<DetectableGame> {
    builtin_supported_games()
        .into_iter()
        .map(|game| DetectableGame {
            project_id: game.project_id,
            display_name: game.display_name,
        })
        .collect()
}

#[tauri::command]
pub async fn get_detected_games(state: State<'_, AppState>) -> Result<Vec<DetectedGame>, String> {
    let supported_games = builtin_supported_games();
    let scan_games = supported_games.clone();
    let Ok(live_report) =
        tauri::async_runtime::spawn_blocking(move || scan_system(&scan_games)).await
    else {
        return Err("ODIUM-GAME-005".to_owned());
    };
    for issue in &live_report.issues {
        tracing::warn!(
            support_code = issue.support_code,
            store = ?issue.store,
            "live game revalidation skipped a store record"
        );
    }
    let store = state.store()?;
    let persisted = store
        .list_detected_games()
        .map_err(|error| state.map_data_error(&error))?;
    let mut verified = live_report.installations;
    for installation in persisted
        .into_iter()
        .filter(|installation| installation.store == GameStore::Manual)
    {
        let Some(game) = supported_games
            .iter()
            .find(|game| game.project_id == installation.project_id)
        else {
            store
                .remove_manual_game(&installation.project_id)
                .map_err(|error| state.map_data_error(&error))?;
            continue;
        };
        match validate_manual_path(game, &installation.install_path) {
            Ok(fresh) => verified.push(fresh),
            Err(error) => {
                tracing::warn!(
                    support_code = error.support_code(),
                    project_id = installation.project_id,
                    "persisted manual game installation no longer verifies"
                );
                store
                    .remove_manual_game(&installation.project_id)
                    .map_err(|data_error| state.map_data_error(&data_error))?;
            }
        }
    }
    verified.sort_by(|left, right| {
        (
            &left.project_id,
            left.store,
            &left.store_game_id,
            &left.install_path,
        )
            .cmp(&(
                &right.project_id,
                right.store,
                &right.store_game_id,
                &right.install_path,
            ))
    });
    Ok(verified)
}

#[tauri::command]
pub async fn scan_games(state: State<'_, AppState>) -> Result<ScanReport, String> {
    let operation_id = state
        .store()?
        .begin_operation(OperationKind::DetectGame, None)
        .map_err(|error| state.map_data_error(&error))?;
    let games = builtin_supported_games();
    let Ok(report) = tauri::async_runtime::spawn_blocking(move || scan_system(&games)).await else {
        let _ = state.store()?.finish_operation(
            operation_id,
            OperationStatus::Failed,
            Some("ODIUM-GAME-005"),
        );
        return Err("ODIUM-GAME-005".to_owned());
    };
    for issue in &report.issues {
        tracing::warn!(
            support_code = issue.support_code,
            store = ?issue.store,
            "game store scan reported a recoverable issue"
        );
    }
    {
        let store = state.store()?;
        if let Err(error) = store.replace_detected_games(&report.installations) {
            let _ = store.finish_operation(
                operation_id,
                OperationStatus::Failed,
                Some(AppState::DATA_ERROR_CODE),
            );
            return Err(state.map_data_error(&error));
        }
        store
            .finish_operation(operation_id, OperationStatus::Completed, None)
            .map_err(|error| state.map_data_error(&error))?;
    }
    Ok(report)
}

#[tauri::command]
pub async fn add_manual_game(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
) -> Result<Option<DetectedGame>, String> {
    let Some(selected) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let selected = selected.into_path().map_err(|_| "ODIUM-GAME-005")?;
    let games = builtin_supported_games();
    let game = games
        .iter()
        .find(|game| game.project_id == project_id)
        .ok_or("ODIUM-GAME-005")?;
    let detected = validate_manual_path(game, &selected).map_err(|error| {
        tracing::warn!(
            support_code = error.support_code(),
            "manual game folder was rejected"
        );
        error.support_code()
    })?;
    state
        .store()?
        .save_manual_game(&detected)
        .map_err(|error| state.map_data_error(&error))?;
    Ok(Some(detected))
}
