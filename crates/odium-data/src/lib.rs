use std::fs;
use std::path::Path;

use odium_core::OperationKind;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const SCHEMA_VERSION: i64 = 5;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("yerel veri klasörü oluşturulamadı")]
    CreateDirectory(#[source] std::io::Error),
    #[error("SQLite işlemi başarısız oldu")]
    Sqlite(#[from] rusqlite::Error),
    #[error("yerel veri serileştirilemedi")]
    Serialize(#[from] serde_json::Error),
    #[error("bildirim türü geçersiz: {0}")]
    InvalidNotificationKind(String),
    #[error("işlem durumu geçersiz: {0}")]
    InvalidOperationStatus(String),
    #[error("tercih değeri geçersiz: {0}")]
    InvalidPreferences(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
#[allow(clippy::struct_excessive_bools)] // Mirrors independent user-facing switches.
pub struct Preferences {
    pub sidebar_collapsed: bool,
    pub reduced_motion: bool,
    pub compact_mode: bool,
    pub background_effects: bool,
    pub auto_scan_games: bool,
    pub auto_resume_downloads: bool,
    pub launch_at_startup: bool,
    pub beta_channel: bool,
    pub anonymous_crash_reports: bool,
    pub close_behavior: CloseBehavior,
    pub download_limit_mbps: u32,
    pub concurrent_downloads: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloseBehavior {
    Quit,
    Tray,
    TrayWhileDownloading,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CacheEntry {
    pub key: String,
    pub etag: Option<String>,
    pub payload: String,
    pub expires_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedContent {
    pub entry: CacheEntry,
    pub stale: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationKind {
    Info,
    Success,
    Warning,
    Error,
}

impl NotificationKind {
    const fn as_database_value(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    fn from_database_value(value: String) -> Result<Self, DataError> {
        match value.as_str() {
            "info" => Ok(Self::Info),
            "success" => Ok(Self::Success),
            "warning" => Ok(Self::Warning),
            "error" => Ok(Self::Error),
            _ => Err(DataError::InvalidNotificationKind(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewNotification {
    pub kind: NotificationKind,
    pub title: String,
    pub body: String,
    pub action_route: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Notification {
    pub id: i64,
    pub kind: NotificationKind,
    pub title: String,
    pub body: String,
    pub action_route: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OperationStatus {
    Running,
    Completed,
    Failed,
    Interrupted,
}

impl OperationStatus {
    fn from_database_value(value: String) -> Result<Self, DataError> {
        match value.as_str() {
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "interrupted" => Ok(Self::Interrupted),
            _ => Err(DataError::InvalidOperationStatus(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OperationRecord {
    pub id: i64,
    pub kind: OperationKind,
    pub subject_id: Option<String>,
    pub status: OperationStatus,
    pub error_code: Option<String>,
    pub started_at: i64,
    pub finished_at: Option<i64>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            sidebar_collapsed: false,
            reduced_motion: false,
            compact_mode: false,
            background_effects: true,
            auto_scan_games: true,
            auto_resume_downloads: true,
            launch_at_startup: false,
            beta_channel: false,
            anonymous_crash_reports: false,
            close_behavior: CloseBehavior::TrayWhileDownloading,
            download_limit_mbps: 0,
            concurrent_downloads: 2,
        }
    }
}

impl Preferences {
    fn validate(&self) -> Result<(), DataError> {
        if !(1..=4).contains(&self.concurrent_downloads) {
            return Err(DataError::InvalidPreferences(
                "concurrentDownloads must be between 1 and 4",
            ));
        }
        if self.download_limit_mbps > 10_000 {
            return Err(DataError::InvalidPreferences(
                "downloadLimitMbps exceeds the supported limit",
            ));
        }
        Ok(())
    }
}

pub struct LocalStore {
    connection: Connection,
}

impl LocalStore {
    /// Opens the local database and applies all known migrations.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when the data directory cannot be created, the
    /// database cannot be opened, or a migration fails.
    pub fn open(path: &Path) -> Result<Self, DataError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(DataError::CreateDirectory)?;
        }

        let connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        migrate(&connection)?;

        Ok(Self { connection })
    }

    /// Loads user preferences or returns product defaults for a new profile.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when the database row cannot be read or decoded.
    pub fn load_preferences(&self) -> Result<Preferences, DataError> {
        let payload = self
            .connection
            .query_row("SELECT payload FROM preferences WHERE id = 1", [], |row| {
                row.get::<_, String>(0)
            })
            .optional()?;

        payload.map_or_else(
            || Ok(Preferences::default()),
            |json| Ok(serde_json::from_str(&json)?),
        )
    }

    /// Atomically replaces the single persisted preference document.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when serialization or the database write fails.
    pub fn save_preferences(&self, preferences: &Preferences) -> Result<(), DataError> {
        preferences.validate()?;
        let payload = serde_json::to_string(preferences)?;
        self.connection.execute(
            "INSERT INTO preferences (id, payload, updated_at)
             VALUES (1, ?1, unixepoch())
             ON CONFLICT(id) DO UPDATE
             SET payload = excluded.payload, updated_at = excluded.updated_at",
            params![payload],
        )?;
        Ok(())
    }

    /// Loads the last known main-window placement.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when the state cannot be read from `SQLite`.
    pub fn load_window_state(&self) -> Result<Option<WindowState>, DataError> {
        self.connection
            .query_row(
                "SELECT x, y, width, height, maximized
                 FROM window_state WHERE id = 1",
                [],
                |row| {
                    Ok(WindowState {
                        x: row.get(0)?,
                        y: row.get(1)?,
                        width: row.get(2)?,
                        height: row.get(3)?,
                        maximized: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(DataError::from)
    }

    /// Persists main-window placement as a single atomic row.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` rejects the state.
    pub fn save_window_state(&self, state: &WindowState) -> Result<(), DataError> {
        self.connection.execute(
            "INSERT INTO window_state
                (id, x, y, width, height, maximized, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, unixepoch())
             ON CONFLICT(id) DO UPDATE SET
                x = excluded.x,
                y = excluded.y,
                width = excluded.width,
                height = excluded.height,
                maximized = excluded.maximized,
                updated_at = excluded.updated_at",
            params![state.x, state.y, state.width, state.height, state.maximized],
        )?;
        Ok(())
    }

    /// Inserts or replaces an HTTP/cache-provider response.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` rejects the entry.
    pub fn put_cache_entry(&self, entry: &CacheEntry) -> Result<(), DataError> {
        self.connection.execute(
            "INSERT INTO cache_entries
                (cache_key, etag, payload, expires_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, unixepoch())
             ON CONFLICT(cache_key) DO UPDATE SET
                etag = excluded.etag,
                payload = excluded.payload,
                expires_at = excluded.expires_at,
                updated_at = excluded.updated_at",
            params![entry.key, entry.etag, entry.payload, entry.expires_at],
        )?;
        Ok(())
    }

    /// Reads cached content without discarding expired offline data.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` cannot read the entry.
    pub fn get_cache_entry(&self, key: &str, now: i64) -> Result<Option<CachedContent>, DataError> {
        self.connection
            .query_row(
                "SELECT cache_key, etag, payload, expires_at
                 FROM cache_entries WHERE cache_key = ?1",
                [key],
                |row| {
                    let entry = CacheEntry {
                        key: row.get(0)?,
                        etag: row.get(1)?,
                        payload: row.get(2)?,
                        expires_at: row.get(3)?,
                    };
                    Ok(CachedContent {
                        stale: now > entry.expires_at,
                        entry,
                    })
                },
            )
            .optional()
            .map_err(DataError::from)
    }

    /// Adds a durable in-app notification and returns its identifier.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` rejects the notification.
    pub fn enqueue_notification(&self, notification: &NewNotification) -> Result<i64, DataError> {
        self.connection.execute(
            "INSERT INTO notifications
                (kind, title, body, action_route, created_at)
             VALUES (?1, ?2, ?3, ?4, unixepoch())",
            params![
                notification.kind.as_database_value(),
                notification.title,
                notification.body,
                notification.action_route
            ],
        )?;
        Ok(self.connection.last_insert_rowid())
    }

    /// Returns unread notifications newest first.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when a row is corrupt or cannot be read.
    pub fn list_unread_notifications(&self) -> Result<Vec<Notification>, DataError> {
        let mut statement = self.connection.prepare(
            "SELECT id, kind, title, body, action_route, created_at
             FROM notifications
             WHERE read_at IS NULL
             ORDER BY created_at DESC, id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, i64>(5)?,
            ))
        })?;

        rows.map(|row| {
            let (id, kind, title, body, action_route, created_at) = row?;
            Ok(Notification {
                id,
                kind: NotificationKind::from_database_value(kind)?,
                title,
                body,
                action_route,
                created_at,
            })
        })
        .collect()
    }

    /// Acknowledges a notification without deleting its audit history.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` cannot update the row.
    pub fn mark_notification_read(&self, notification_id: i64) -> Result<(), DataError> {
        self.connection.execute(
            "UPDATE notifications
             SET read_at = unixepoch()
             WHERE id = ?1 AND read_at IS NULL",
            [notification_id],
        )?;
        Ok(())
    }

    /// Starts a durable operation that can be reconciled after a process crash.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when the operation kind cannot be encoded or
    /// `SQLite` rejects the row.
    pub fn begin_operation(
        &self,
        kind: OperationKind,
        subject_id: Option<&str>,
    ) -> Result<i64, DataError> {
        let kind = serde_json::to_string(&kind)?;
        self.connection.execute(
            "INSERT INTO operations
                (kind, subject_id, status, started_at)
             VALUES (?1, ?2, 'running', unixepoch())",
            params![kind, subject_id],
        )?;
        Ok(self.connection.last_insert_rowid())
    }

    /// Returns a durable operation by identifier.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when a row is corrupt or cannot be read.
    pub fn get_operation(&self, operation_id: i64) -> Result<Option<OperationRecord>, DataError> {
        let row = self
            .connection
            .query_row(
                "SELECT id, kind, subject_id, status, error_code,
                        started_at, finished_at
                 FROM operations WHERE id = ?1",
                [operation_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, Option<i64>>(6)?,
                    ))
                },
            )
            .optional()?;

        row.map(
            |(id, kind, subject_id, status, error_code, started_at, finished_at)| {
                Ok(OperationRecord {
                    id,
                    kind: serde_json::from_str(&kind)?,
                    subject_id,
                    status: OperationStatus::from_database_value(status)?,
                    error_code,
                    started_at,
                    finished_at,
                })
            },
        )
        .transpose()
    }

    /// Marks operations left running by a previous process as interrupted.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` cannot update incomplete operations.
    pub fn reconcile_incomplete_operations(&self) -> Result<usize, DataError> {
        self.connection
            .execute(
                "UPDATE operations
                 SET status = 'interrupted',
                     error_code = 'ODIUM-RECOVERY-011',
                     finished_at = unixepoch()
                 WHERE status = 'running'",
                [],
            )
            .map_err(DataError::from)
    }
}

fn migrate(connection: &Connection) -> Result<(), rusqlite::Error> {
    let current_version =
        connection.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))?;

    if current_version < 1 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE preferences (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                payload TEXT NOT NULL CHECK (json_valid(payload)),
                updated_at INTEGER NOT NULL
            );
            PRAGMA user_version = 1;",
        )?;
        transaction.commit()?;
    }

    if current_version < 2 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE window_state (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                x INTEGER NOT NULL,
                y INTEGER NOT NULL,
                width INTEGER NOT NULL CHECK (width >= 1024),
                height INTEGER NOT NULL CHECK (height >= 640),
                maximized INTEGER NOT NULL CHECK (maximized IN (0, 1)),
                updated_at INTEGER NOT NULL
            );
            PRAGMA user_version = 2;",
        )?;
        transaction.commit()?;
    }

    if current_version < 3 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE cache_entries (
                cache_key TEXT PRIMARY KEY,
                etag TEXT,
                payload TEXT NOT NULL,
                expires_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            PRAGMA user_version = 3;",
        )?;
        transaction.commit()?;
    }

    if current_version < 4 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE notifications (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL CHECK (
                    kind IN ('info', 'success', 'warning', 'error')
                ),
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                action_route TEXT,
                created_at INTEGER NOT NULL,
                read_at INTEGER
            );
            CREATE INDEX notifications_unread_idx
                ON notifications(read_at, created_at DESC);
            PRAGMA user_version = 4;",
        )?;
        transaction.commit()?;
    }

    if current_version < 5 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE operations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                subject_id TEXT,
                status TEXT NOT NULL CHECK (
                    status IN ('running', 'completed', 'failed', 'interrupted')
                ),
                error_code TEXT,
                started_at INTEGER NOT NULL,
                finished_at INTEGER
            );
            CREATE INDEX operations_status_idx ON operations(status);
            PRAGMA user_version = 5;",
        )?;
        transaction.commit()?;
    }

    debug_assert_eq!(SCHEMA_VERSION, 5);
    Ok(())
}

#[cfg(test)]
mod tests {
    use odium_core::OperationKind;

    use super::{
        CacheEntry, CloseBehavior, LocalStore, NewNotification, NotificationKind, OperationStatus,
        Preferences, WindowState,
    };

    #[test]
    fn preferences_survive_reopening_the_database() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let database_path = directory.path().join("odium.db");
        let expected = Preferences {
            reduced_motion: true,
            concurrent_downloads: 3,
            ..Preferences::default()
        };

        {
            let store = LocalStore::open(&database_path).expect("open database");
            store.save_preferences(&expected).expect("save preferences");
        }

        let reopened = LocalStore::open(&database_path).expect("reopen database");
        assert_eq!(
            reopened.load_preferences().expect("load preferences"),
            expected
        );
    }

    #[test]
    fn new_profiles_receive_safe_product_defaults() {
        let defaults = Preferences::default();

        assert!(defaults.background_effects);
        assert!(defaults.auto_scan_games);
        assert!(defaults.auto_resume_downloads);
        assert!(!defaults.launch_at_startup);
        assert!(!defaults.beta_channel);
        assert!(!defaults.anonymous_crash_reports);
        assert_eq!(defaults.close_behavior, CloseBehavior::TrayWhileDownloading);
        assert_eq!(defaults.download_limit_mbps, 0);
        assert_eq!(defaults.concurrent_downloads, 2);
    }

    #[test]
    fn invalid_preferences_are_rejected_before_persistence() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let invalid = Preferences {
            concurrent_downloads: 0,
            ..Preferences::default()
        };

        assert!(store.save_preferences(&invalid).is_err());
        assert_eq!(
            store.load_preferences().expect("load defaults"),
            Preferences::default()
        );
    }

    #[test]
    fn window_state_survives_reopening_the_database() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let database_path = directory.path().join("odium.db");
        let expected = WindowState {
            x: 120,
            y: 80,
            width: 1366,
            height: 768,
            maximized: true,
        };

        {
            let store = LocalStore::open(&database_path).expect("open database");
            store
                .save_window_state(&expected)
                .expect("save window state");
        }

        let reopened = LocalStore::open(&database_path).expect("reopen database");
        assert_eq!(
            reopened.load_window_state().expect("load window state"),
            Some(expected)
        );
    }

    #[test]
    fn cached_content_is_retained_and_reported_as_stale_after_expiry() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let entry = CacheEntry {
            key: "catalog:tr".to_owned(),
            etag: Some("\"catalog-v7\"".to_owned()),
            payload: r#"{"projects":[]}"#.to_owned(),
            expires_at: 1_000,
        };

        store.put_cache_entry(&entry).expect("cache content");

        let fresh = store
            .get_cache_entry("catalog:tr", 999)
            .expect("read cache")
            .expect("cache exists");
        let stale = store
            .get_cache_entry("catalog:tr", 1_001)
            .expect("read stale cache")
            .expect("stale cache still exists");

        assert!(!fresh.stale);
        assert!(stale.stale);
        assert_eq!(stale.entry, entry);
    }

    #[test]
    fn notifications_remain_unread_until_explicitly_acknowledged() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let notification = NewNotification {
            kind: NotificationKind::Info,
            title: "Katalog hazır".to_owned(),
            body: "Son proje listesi önbelleğe alındı.".to_owned(),
            action_route: Some("/explore".to_owned()),
        };

        let notification_id = store
            .enqueue_notification(&notification)
            .expect("enqueue notification");
        let unread = store.list_unread_notifications().expect("list unread");

        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].id, notification_id);
        assert_eq!(unread[0].title, notification.title);

        store
            .mark_notification_read(notification_id)
            .expect("mark read");
        assert!(
            store
                .list_unread_notifications()
                .expect("list unread after acknowledgement")
                .is_empty()
        );
    }

    #[test]
    fn startup_reconciliation_marks_abandoned_operations_as_interrupted() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let database_path = directory.path().join("odium.db");

        let operation_id = {
            let store = LocalStore::open(&database_path).expect("open database");
            store
                .begin_operation(OperationKind::DownloadPackage, Some("miside"))
                .expect("begin operation")
        };

        let reopened = LocalStore::open(&database_path).expect("reopen database");
        assert_eq!(
            reopened
                .reconcile_incomplete_operations()
                .expect("reconcile operations"),
            1
        );
        let operation = reopened
            .get_operation(operation_id)
            .expect("load operation")
            .expect("operation exists");

        assert_eq!(operation.status, OperationStatus::Interrupted);
        assert_eq!(operation.error_code.as_deref(), Some("ODIUM-RECOVERY-011"));
    }
}
