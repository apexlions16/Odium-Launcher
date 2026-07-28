use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use odium_data::{CloseBehavior, DataError, LocalStore};
use odium_logging::{LogRedactor, LoggingGuard};

pub struct AppState {
    store: Mutex<LocalStore>,
    redactor: LogRedactor,
    recovered_operations: usize,
    exit_requested: AtomicBool,
    active_downloads: AtomicUsize,
    _log_guard: LoggingGuard,
}

impl AppState {
    pub const DATA_ERROR_CODE: &'static str = "ODIUM-DATA-012";

    pub fn new(
        store: LocalStore,
        redactor: LogRedactor,
        recovered_operations: usize,
        log_guard: LoggingGuard,
    ) -> Self {
        Self {
            store: Mutex::new(store),
            redactor,
            recovered_operations,
            exit_requested: AtomicBool::new(false),
            active_downloads: AtomicUsize::new(0),
            _log_guard: log_guard,
        }
    }

    pub fn store(&self) -> Result<MutexGuard<'_, LocalStore>, String> {
        self.store.lock().map_err(|_| {
            tracing::error!(
                support_code = Self::DATA_ERROR_CODE,
                "local store mutex was poisoned"
            );
            Self::DATA_ERROR_CODE.to_owned()
        })
    }

    pub fn map_data_error(&self, error: &DataError) -> String {
        let safe_error = self.redactor.redact(&error.to_string());
        tracing::error!(
            support_code = Self::DATA_ERROR_CODE,
            error = %safe_error,
            "local data operation failed"
        );
        Self::DATA_ERROR_CODE.to_owned()
    }

    pub const fn recovered_operations(&self) -> usize {
        self.recovered_operations
    }

    pub fn request_exit(&self) {
        self.exit_requested.store(true, Ordering::Release);
    }

    pub fn exit_requested(&self) -> bool {
        self.exit_requested.load(Ordering::Acquire)
    }

    pub fn should_hide_on_close(&self) -> bool {
        let Ok(store) = self.store() else {
            return false;
        };
        let Ok(preferences) = store.load_preferences() else {
            return false;
        };

        match preferences.close_behavior {
            CloseBehavior::Quit => false,
            CloseBehavior::Tray => true,
            CloseBehavior::TrayWhileDownloading => {
                self.active_downloads.load(Ordering::Acquire) > 0
            }
        }
    }
}
