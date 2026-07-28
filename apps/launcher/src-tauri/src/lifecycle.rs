use std::error::Error;

use odium_data::{LocalStore, NewNotification, NotificationKind, NotificationTopic, WindowState};
use odium_logging::{LogRedactor, init_json_logging};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle, Manager, PhysicalPosition, PhysicalSize, Window};

use crate::native_i18n;
use crate::state::AppState;

pub fn setup(app: &mut App) -> Result<(), Box<dyn Error>> {
    let app_data_directory = app.path().app_local_data_dir()?;
    let log_directory = app.path().app_log_dir()?;
    let home_directory = app.path().home_dir()?;

    let redactor = LogRedactor::new(&home_directory.to_string_lossy())?;
    let log_guard = init_json_logging(&log_directory, redactor.clone())?;
    let open_result = LocalStore::open_resilient(&app_data_directory.join("odium-launcher.db"))?;
    let quarantined_database = open_result.quarantined_database;
    let store = open_result.store;

    if let Some(quarantined_path) = quarantined_database {
        let quarantine_name = quarantined_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("odium-launcher.db.corrupt");
        store.enqueue_notification(&NewNotification {
            dedupe_key: format!("database-recovery:{quarantine_name}"),
            topic: NotificationTopic::Recovery,
            kind: NotificationKind::Warning,
            title_key: "notificationEvents.databaseRecovery.title".to_owned(),
            body_key: "notificationEvents.databaseRecovery.body".to_owned(),
            variables: serde_json::json!({}),
            action_route: Some("/support".to_owned()),
        })?;
        tracing::error!(
            support_code = "ODIUM-DATA-014",
            "corrupt local database was quarantined and recreated"
        );
    }
    let recovered_operations = store.reconcile_incomplete_operations()?;

    if recovered_operations > 0 {
        tracing::warn!(
            support_code = "ODIUM-RECOVERY-011",
            recovered_operations,
            "abandoned operations were reconciled at startup"
        );
    }

    restore_main_window(app, &store);
    app.manage(AppState::new(
        store,
        redactor,
        recovered_operations,
        log_guard,
    ));
    create_tray(app, &native_i18n::messages()?)?;
    tracing::info!(storage = "sqlite", "Odium Launcher lifecycle initialized");

    Ok(())
}

pub fn persist_main_window(window: &Window) {
    if window.label() != "main" {
        return;
    }

    let Ok(position) = window.outer_position() else {
        return;
    };
    let Ok(size) = window.inner_size() else {
        return;
    };
    let Ok(maximized) = window.is_maximized() else {
        return;
    };
    let state = window.state::<AppState>();
    let window_state = WindowState {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized,
    };

    let result = state.store().and_then(|store| {
        store
            .save_window_state(&window_state)
            .map_err(|error| state.map_data_error(&error))
    });
    if let Err(code) = result {
        tracing::error!(support_code = %code, "window state could not be persisted");
    }
}

pub fn handle_close_requested(window: &Window, api: &tauri::CloseRequestApi) {
    let state = window.state::<AppState>();
    persist_main_window(window);

    if !state.exit_requested() && state.should_hide_on_close() {
        api.prevent_close();
        if let Err(error) = window.hide() {
            tracing::error!(
                support_code = "ODIUM-WINDOW-013",
                error = %error,
                "window could not be hidden to tray"
            );
        }
    }
}

fn restore_main_window(app: &App, store: &LocalStore) {
    let Ok(Some(state)) = store.load_window_state() else {
        return;
    };
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.available_monitors().is_ok_and(|monitors| {
        let monitor_rectangles = monitors
            .iter()
            .map(|monitor| {
                let position = monitor.position();
                let size = monitor.size();
                (position.x, position.y, size.width, size.height)
            })
            .collect::<Vec<_>>();
        window_state_is_visible(&state, &monitor_rectangles)
    });

    let restore_failed = visible
        && window
            .set_size(PhysicalSize::new(state.width, state.height))
            .and_then(|()| window.set_position(PhysicalPosition::new(state.x, state.y)))
            .is_err();
    if !visible || restore_failed {
        let _ = window.center();
    }

    if state.maximized {
        let _ = window.maximize();
    }
}

fn window_state_is_visible(state: &WindowState, monitors: &[(i32, i32, u32, u32)]) -> bool {
    const MIN_VISIBLE_PIXELS: i64 = 100;
    let window_left = i64::from(state.x);
    let window_top = i64::from(state.y);
    let window_right = window_left + i64::from(state.width);
    let window_bottom = window_top + i64::from(state.height);

    monitors.iter().any(|(x, y, width, height)| {
        let monitor_left = i64::from(*x);
        let monitor_top = i64::from(*y);
        let monitor_right = monitor_left + i64::from(*width);
        let monitor_bottom = monitor_top + i64::from(*height);
        let visible_width = window_right.min(monitor_right) - window_left.max(monitor_left);
        let visible_height = window_bottom.min(monitor_bottom) - window_top.max(monitor_top);
        visible_width >= MIN_VISIBLE_PIXELS && visible_height >= MIN_VISIBLE_PIXELS
    })
}

fn create_tray(app: &App, messages: &native_i18n::NativeMessages) -> Result<(), tauri::Error> {
    let show = MenuItem::with_id(app, "tray-show", &messages.tray_show, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", &messages.tray_quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let mut builder = TrayIconBuilder::with_id("odium-main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("Odium Launcher")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray-show" => show_main_window(app),
            "tray-quit" => {
                let state = app.state::<AppState>();
                state.request_exit();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.close();
                }
                app.exit(0);
            }
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use odium_data::WindowState;

    use super::window_state_is_visible;

    #[test]
    fn disconnected_monitor_coordinates_are_not_considered_visible() {
        let state = WindowState {
            x: 3_000,
            y: 200,
            width: 1_280,
            height: 720,
            maximized: false,
        };

        assert!(!window_state_is_visible(&state, &[(0, 0, 1_920, 1_080)]));
    }

    #[test]
    fn a_partially_visible_window_can_be_restored() {
        let state = WindowState {
            x: 1_850,
            y: 200,
            width: 1_280,
            height: 720,
            maximized: false,
        };

        assert!(window_state_is_visible(
            &state,
            &[(0, 0, 1_920, 1_080), (1_920, 0, 1_920, 1_080)]
        ));
    }
}
