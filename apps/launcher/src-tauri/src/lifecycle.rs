use std::error::Error;

use odium_data::{LocalStore, NewNotification, NotificationKind, WindowState};
use odium_logging::{LogRedactor, init_json_logging};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle, Manager, PhysicalPosition, PhysicalSize, Window};

use crate::state::AppState;

pub fn setup(app: &mut App) -> Result<(), Box<dyn Error>> {
    let app_data_directory = app.path().app_local_data_dir()?;
    let log_directory = app.path().app_log_dir()?;
    let home_directory = app.path().home_dir()?;

    let log_guard = init_json_logging(&log_directory)?;
    let redactor = LogRedactor::new(&home_directory.to_string_lossy())?;
    let store = LocalStore::open(&app_data_directory.join("odium-launcher.db"))?;
    let recovered_operations = store.reconcile_incomplete_operations()?;

    if recovered_operations > 0 {
        store.enqueue_notification(&NewNotification {
            kind: NotificationKind::Warning,
            title: "Yarım işlem güvenli biçimde durduruldu".to_owned(),
            body: format!(
                "{recovered_operations} yarım işlem açılışta uzlaştırıldı. \
                 Oyun dosyalarına yeni bir işlem başlatılmadı."
            ),
            action_route: Some("/downloads".to_owned()),
        })?;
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
    create_tray(app)?;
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

    if window
        .set_size(PhysicalSize::new(state.width, state.height))
        .and_then(|()| window.set_position(PhysicalPosition::new(state.x, state.y)))
        .is_err()
    {
        let _ = window.center();
        return;
    }

    if state.maximized {
        let _ = window.maximize();
    }
}

fn create_tray(app: &App) -> Result<(), tauri::Error> {
    let show = MenuItem::with_id(app, "tray-show", "Odium Launcher'ı Aç", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", "Çıkış", true, None::<&str>)?;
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
