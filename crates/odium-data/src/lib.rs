use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use odium_core::OperationKind;
use odium_game_detection::DetectedGame;
use rusqlite::{Connection, ErrorCode, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const SCHEMA_VERSION: i64 = 9;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("yerel veri klasörü oluşturulamadı")]
    CreateDirectory(#[source] std::io::Error),
    #[error("SQLite işlemi başarısız oldu")]
    Sqlite(#[from] rusqlite::Error),
    #[error("local database integrity check failed: {0}")]
    IntegrityFailed(String),
    #[error("corrupt local database could not be quarantined")]
    QuarantineDatabase(#[source] std::io::Error),
    #[error("yerel veri serileştirilemedi")]
    Serialize(#[from] serde_json::Error),
    #[error("bildirim türü geçersiz: {0}")]
    InvalidNotificationKind(String),
    #[error("invalid notification topic: {0}")]
    InvalidNotificationTopic(String),
    #[error("işlem durumu geçersiz: {0}")]
    InvalidOperationStatus(String),
    #[error("operation is no longer running")]
    InvalidOperationTransition,
    #[error("detected game record is invalid")]
    InvalidDetectedGame,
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
    pub dedupe_key: String,
    pub topic: NotificationTopic,
    pub kind: NotificationKind,
    pub title_key: String,
    pub body_key: String,
    pub variables: serde_json::Value,
    pub action_route: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationTopic {
    Recovery,
    NewProject,
    NewVersion,
    ModUpdate,
    LauncherUpdate,
    News,
    DownloadCompleted,
    OperationFailed,
}

impl NotificationTopic {
    const fn as_database_value(self) -> &'static str {
        match self {
            Self::Recovery => "recovery",
            Self::NewProject => "new-project",
            Self::NewVersion => "new-version",
            Self::ModUpdate => "mod-update",
            Self::LauncherUpdate => "launcher-update",
            Self::News => "news",
            Self::DownloadCompleted => "download-completed",
            Self::OperationFailed => "operation-failed",
        }
    }

    fn from_database_value(value: String) -> Result<Self, DataError> {
        match value.as_str() {
            "recovery" => Ok(Self::Recovery),
            "new-project" => Ok(Self::NewProject),
            "new-version" => Ok(Self::NewVersion),
            "mod-update" => Ok(Self::ModUpdate),
            "launcher-update" => Ok(Self::LauncherUpdate),
            "news" => Ok(Self::News),
            "download-completed" => Ok(Self::DownloadCompleted),
            "operation-failed" => Ok(Self::OperationFailed),
            _ => Err(DataError::InvalidNotificationTopic(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Notification {
    pub id: i64,
    pub topic: NotificationTopic,
    pub kind: NotificationKind,
    pub title_key: String,
    pub body_key: String,
    pub variables: serde_json::Value,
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
    const fn as_database_value(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Interrupted => "interrupted",
        }
    }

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

pub struct StoreOpenResult {
    pub store: LocalStore,
    pub quarantined_database: Option<PathBuf>,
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

        Self::open_checked(path)
    }

    /// Opens a checked database and quarantines a corrupt file before creating
    /// a clean replacement.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when the database is healthy but cannot be opened,
    /// or when a corrupt file cannot be moved to a recoverable quarantine path.
    pub fn open_resilient(path: &Path) -> Result<StoreOpenResult, DataError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(DataError::CreateDirectory)?;
        }

        match Self::open_checked(path) {
            Ok(store) => Ok(StoreOpenResult {
                store,
                quarantined_database: None,
            }),
            Err(error) if is_corruption_error(&error) => {
                let quarantined_database = quarantine_database(path)?;
                let store = Self::open_checked(path)?;
                Ok(StoreOpenResult {
                    store,
                    quarantined_database: Some(quarantined_database),
                })
            }
            Err(error) => Err(error),
        }
    }

    fn open_checked(path: &Path) -> Result<Self, DataError> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        migrate(&connection)?;
        verify_integrity(&connection)?;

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

    /// Atomically replaces the automatic store-detection snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] for invalid manual records or failed `SQLite` writes.
    pub fn replace_detected_games(&self, games: &[DetectedGame]) -> Result<(), DataError> {
        if games
            .iter()
            .any(|game| game.store == odium_game_detection::GameStore::Manual)
        {
            return Err(DataError::InvalidDetectedGame);
        }
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("DELETE FROM detected_games WHERE store <> 'manual'", [])?;
        for game in games {
            insert_detected_game(&transaction, game)?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Loads every verified automatic and manual game installation.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when a persisted record cannot be read or decoded.
    pub fn list_detected_games(&self) -> Result<Vec<DetectedGame>, DataError> {
        let mut statement = self.connection.prepare(
            "SELECT game_installations.payload
             FROM game_installations
             INNER JOIN detected_games
                ON detected_games.id = game_installations.detected_game_id
             ORDER BY detected_games.project_id, detected_games.store,
                      detected_games.store_game_id, game_installations.install_path",
        )?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.map(|row| {
            let payload = row?;
            serde_json::from_str(&payload).map_err(DataError::from)
        })
        .collect()
    }

    /// Saves a manually selected installation after backend verification.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] for non-manual records, failed integrity checks,
    /// or failed `SQLite` writes.
    pub fn save_manual_game(&self, game: &DetectedGame) -> Result<(), DataError> {
        if game.store != odium_game_detection::GameStore::Manual {
            return Err(DataError::InvalidDetectedGame);
        }
        verify_integrity(&self.connection)?;
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM detected_games
             WHERE project_id = ?1 AND store = 'manual'",
            [&game.project_id],
        )?;
        insert_detected_game(&transaction, game)?;
        transaction.execute(
            "INSERT INTO manual_game_paths
                (project_id, install_path, signature_id, verified_at)
             VALUES (?1, ?2, ?3, unixepoch())
             ON CONFLICT(project_id) DO UPDATE SET
                install_path = excluded.install_path,
                signature_id = excluded.signature_id,
                verified_at = excluded.verified_at",
            params![
                game.project_id,
                game.install_path.to_string_lossy(),
                game.signature_id
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Removes a manual installation that no longer passes verification.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` cannot update the manual snapshot.
    pub fn remove_manual_game(&self, project_id: &str) -> Result<(), DataError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM detected_games
             WHERE project_id = ?1 AND store = 'manual'",
            [project_id],
        )?;
        transaction.execute(
            "DELETE FROM manual_game_paths WHERE project_id = ?1",
            [project_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Adds a durable in-app notification and returns its identifier.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` rejects the notification.
    pub fn enqueue_notification(&self, notification: &NewNotification) -> Result<i64, DataError> {
        insert_notification(&self.connection, notification)
    }

    /// Returns unread notifications newest first.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when a row is corrupt or cannot be read.
    pub fn list_unread_notifications(&self) -> Result<Vec<Notification>, DataError> {
        let mut statement = self.connection.prepare(
            "SELECT id, topic, kind, title, body, variables, action_route, created_at
             FROM notifications
             WHERE read_at IS NULL AND archived_at IS NULL
             ORDER BY created_at DESC, id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, i64>(7)?,
            ))
        })?;

        rows.map(|row| {
            let (id, topic, kind, title_key, body_key, variables, action_route, created_at) = row?;
            Ok(Notification {
                id,
                topic: NotificationTopic::from_database_value(topic)?,
                kind: NotificationKind::from_database_value(kind)?,
                title_key,
                body_key,
                variables: serde_json::from_str(&variables)?,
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

    /// Archives a notification while retaining its local audit record.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` cannot update the row.
    pub fn archive_notification(&self, notification_id: i64) -> Result<(), DataError> {
        self.connection.execute(
            "UPDATE notifications
             SET archived_at = unixepoch()
             WHERE id = ?1 AND archived_at IS NULL",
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
        verify_integrity(&self.connection)?;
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

    /// Finishes a running operation with an explicit terminal status.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] if the requested status is not terminal, the
    /// operation is already terminal, or `SQLite` rejects the update.
    pub fn finish_operation(
        &self,
        operation_id: i64,
        status: OperationStatus,
        error_code: Option<&str>,
    ) -> Result<(), DataError> {
        if !matches!(status, OperationStatus::Completed | OperationStatus::Failed) {
            return Err(DataError::InvalidOperationTransition);
        }

        let changed = self.connection.execute(
            "UPDATE operations
             SET status = ?1, error_code = ?2, finished_at = unixepoch()
             WHERE id = ?3 AND status = 'running'",
            params![status.as_database_value(), error_code, operation_id],
        )?;
        if changed == 1 {
            Ok(())
        } else {
            Err(DataError::InvalidOperationTransition)
        }
    }

    /// Reports whether a durable package download is currently running.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when the operation table cannot be read.
    pub fn has_active_downloads(&self) -> Result<bool, DataError> {
        let kind = serde_json::to_string(&OperationKind::DownloadPackage)?;
        self.connection
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM operations
                    WHERE kind = ?1 AND status = 'running'
                )",
                [kind],
                |row| row.get(0),
            )
            .map_err(DataError::from)
    }

    /// Marks operations left running by a previous process as interrupted and
    /// enqueues exactly one recovery notification in the same transaction.
    ///
    /// # Errors
    ///
    /// Returns [`DataError`] when `SQLite` cannot reconcile the operation log.
    pub fn reconcile_incomplete_operations(&self) -> Result<usize, DataError> {
        let transaction = self.connection.unchecked_transaction()?;
        let bounds = transaction.query_row(
            "SELECT MIN(id), MAX(id), COUNT(*)
                 FROM operations WHERE status = 'running'",
            [],
            |row| {
                Ok((
                    row.get::<_, Option<i64>>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            },
        )?;
        let (Some(first_id), Some(last_id), count) = bounds else {
            transaction.commit()?;
            return Ok(0);
        };
        let count = usize::try_from(count).map_err(|_| {
            DataError::IntegrityFailed("operation count exceeds platform limits".to_owned())
        })?;

        transaction.execute(
            "UPDATE operations
             SET status = 'interrupted',
                 error_code = 'ODIUM-RECOVERY-011',
                 finished_at = unixepoch()
             WHERE status = 'running'",
            [],
        )?;
        insert_notification(
            &transaction,
            &NewNotification {
                dedupe_key: format!("recovery:{first_id}-{last_id}"),
                topic: NotificationTopic::Recovery,
                kind: NotificationKind::Warning,
                title_key: "notificationEvents.recovery.title".to_owned(),
                body_key: "notificationEvents.recovery.body".to_owned(),
                variables: serde_json::json!({ "count": count }),
                action_route: Some("/downloads".to_owned()),
            },
        )?;
        transaction.commit()?;
        Ok(count)
    }
}

fn insert_notification(
    connection: &Connection,
    notification: &NewNotification,
) -> Result<i64, DataError> {
    let variables = serde_json::to_string(&notification.variables)?;
    connection.execute(
        "INSERT INTO notifications
            (dedupe_key, topic, kind, title, body, variables, action_route, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, unixepoch())
         ON CONFLICT DO NOTHING",
        params![
            notification.dedupe_key,
            notification.topic.as_database_value(),
            notification.kind.as_database_value(),
            notification.title_key,
            notification.body_key,
            variables,
            notification.action_route
        ],
    )?;
    connection
        .query_row(
            "SELECT id FROM notifications WHERE dedupe_key = ?1",
            [&notification.dedupe_key],
            |row| row.get(0),
        )
        .map_err(DataError::from)
}

fn verify_integrity(connection: &Connection) -> Result<(), DataError> {
    let result = connection.query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))?;
    if result != "ok" {
        return Err(DataError::IntegrityFailed(result));
    }

    let foreign_key_violation = connection
        .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
        .optional()?;
    if foreign_key_violation.is_some() {
        return Err(DataError::IntegrityFailed(
            "foreign key constraint violation".to_owned(),
        ));
    }
    Ok(())
}

fn is_corruption_error(error: &DataError) -> bool {
    match error {
        DataError::IntegrityFailed(_) => true,
        DataError::Sqlite(rusqlite::Error::SqliteFailure(failure, _)) => matches!(
            failure.code,
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase
        ),
        _ => false,
    }
}

fn quarantine_database(path: &Path) -> Result<PathBuf, DataError> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("odium-launcher.db");
    let quarantined = path.with_file_name(format!("{file_name}.corrupt-{timestamp}"));
    fs::rename(path, &quarantined).map_err(DataError::QuarantineDatabase)?;

    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", path.display()));
        if sidecar.exists() {
            let quarantined_sidecar = PathBuf::from(format!("{}{suffix}", quarantined.display()));
            fs::rename(sidecar, quarantined_sidecar).map_err(DataError::QuarantineDatabase)?;
        }
    }
    Ok(quarantined)
}

fn insert_detected_game(connection: &Connection, game: &DetectedGame) -> Result<(), DataError> {
    connection.execute(
        "INSERT INTO detected_games
            (project_id, display_name, store, store_game_id, last_seen_at)
         VALUES (?1, ?2, ?3, ?4, unixepoch())
         ON CONFLICT(project_id, store, store_game_id) DO UPDATE SET
            display_name = excluded.display_name,
            last_seen_at = excluded.last_seen_at",
        params![
            game.project_id,
            game.display_name,
            game.store.as_str(),
            game.store_game_id
        ],
    )?;
    let detected_game_id = connection.query_row(
        "SELECT id FROM detected_games
         WHERE project_id = ?1 AND store = ?2 AND store_game_id = ?3",
        params![game.project_id, game.store.as_str(), game.store_game_id],
        |row| row.get::<_, i64>(0),
    )?;
    let payload = serde_json::to_string(game)?;
    connection.execute(
        "INSERT INTO game_installations
            (detected_game_id, install_path, payload, verified_at)
         VALUES (?1, ?2, ?3, unixepoch())
         ON CONFLICT(detected_game_id, install_path) DO UPDATE SET
            payload = excluded.payload,
            verified_at = excluded.verified_at",
        params![
            detected_game_id,
            game.install_path.to_string_lossy(),
            payload
        ],
    )?;
    Ok(())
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

    if current_version < 6 {
        migrate_notification_metadata(connection)?;
    }

    if current_version < 9 {
        migrate_game_detection(connection, current_version)?;
    }

    debug_assert_eq!(SCHEMA_VERSION, 9);
    Ok(())
}

fn migrate_game_detection(
    connection: &Connection,
    current_version: i64,
) -> Result<(), rusqlite::Error> {
    if current_version < 7 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE detected_games (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id TEXT NOT NULL,
                display_name TEXT NOT NULL,
                store TEXT NOT NULL CHECK (
                    store IN ('steam', 'epic', 'gog', 'manual')
                ),
                store_game_id TEXT NOT NULL,
                last_seen_at INTEGER NOT NULL,
                UNIQUE(project_id, store, store_game_id)
            );
            PRAGMA user_version = 7;",
        )?;
        transaction.commit()?;
    }
    if current_version < 8 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE game_installations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                detected_game_id INTEGER NOT NULL REFERENCES detected_games(id)
                    ON DELETE CASCADE,
                install_path TEXT NOT NULL,
                payload TEXT NOT NULL CHECK (json_valid(payload)),
                verified_at INTEGER NOT NULL,
                UNIQUE(detected_game_id, install_path)
            );
            CREATE INDEX game_installations_detected_idx
                ON game_installations(detected_game_id);
            PRAGMA user_version = 8;",
        )?;
        transaction.commit()?;
    }
    if current_version < 9 {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(
            "CREATE TABLE manual_game_paths (
                project_id TEXT PRIMARY KEY,
                install_path TEXT NOT NULL,
                signature_id TEXT NOT NULL,
                verified_at INTEGER NOT NULL
            );
            PRAGMA user_version = 9;",
        )?;
        transaction.commit()?;
    }
    Ok(())
}

fn migrate_notification_metadata(connection: &Connection) -> Result<(), rusqlite::Error> {
    let transaction = connection.unchecked_transaction()?;
    transaction.execute_batch(
        "ALTER TABLE notifications ADD COLUMN dedupe_key TEXT;
        ALTER TABLE notifications
            ADD COLUMN topic TEXT NOT NULL DEFAULT 'news';
        ALTER TABLE notifications
            ADD COLUMN variables TEXT NOT NULL DEFAULT '{}'
            CHECK (json_valid(variables));
        ALTER TABLE notifications ADD COLUMN archived_at INTEGER;
        CREATE UNIQUE INDEX notifications_dedupe_idx
            ON notifications(dedupe_key)
            WHERE dedupe_key IS NOT NULL;
        CREATE INDEX notifications_active_idx
            ON notifications(archived_at, read_at, created_at DESC);
        PRAGMA user_version = 6;",
    )?;
    transaction.commit()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use odium_core::OperationKind;
    use odium_game_detection::{DetectedGame, GameStore, LaunchTarget};

    use super::{
        CacheEntry, CloseBehavior, LocalStore, NewNotification, NotificationKind,
        NotificationTopic, OperationStatus, Preferences, WindowState,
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
            dedupe_key: "catalog-ready:v7".to_owned(),
            topic: NotificationTopic::News,
            kind: NotificationKind::Info,
            title_key: "notificationEvents.catalogReady.title".to_owned(),
            body_key: "notificationEvents.catalogReady.body".to_owned(),
            variables: serde_json::json!({}),
            action_route: Some("/explore".to_owned()),
        };

        let notification_id = store
            .enqueue_notification(&notification)
            .expect("enqueue notification");
        let unread = store.list_unread_notifications().expect("list unread");

        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].id, notification_id);
        assert_eq!(unread[0].title_key, notification.title_key);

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
    fn notifications_are_deduplicated_and_can_be_archived() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let notification = NewNotification {
            dedupe_key: "launcher-update:0.2.0".to_owned(),
            topic: NotificationTopic::LauncherUpdate,
            kind: NotificationKind::Info,
            title_key: "notificationEvents.launcherUpdate.title".to_owned(),
            body_key: "notificationEvents.launcherUpdate.body".to_owned(),
            variables: serde_json::json!({ "version": "0.2.0" }),
            action_route: Some("/settings".to_owned()),
        };

        let first_id = store
            .enqueue_notification(&notification)
            .expect("enqueue notification");
        let duplicate_id = store
            .enqueue_notification(&notification)
            .expect("deduplicate notification");

        assert_eq!(first_id, duplicate_id);
        assert_eq!(
            store
                .list_unread_notifications()
                .expect("list deduplicated notifications")
                .len(),
            1
        );

        store
            .archive_notification(first_id)
            .expect("archive notification");
        assert!(
            store
                .list_unread_notifications()
                .expect("list after archive")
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
        let notifications = reopened
            .list_unread_notifications()
            .expect("load recovery notification");
        assert_eq!(notifications.len(), 1);
        assert_eq!(notifications[0].topic, NotificationTopic::Recovery);
        assert_eq!(
            notifications[0].variables,
            serde_json::json!({ "count": 1 })
        );
    }

    #[test]
    fn operations_can_complete_and_stop_counting_as_active_downloads() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let operation_id = store
            .begin_operation(OperationKind::DownloadPackage, Some("miside"))
            .expect("begin operation");

        assert!(
            store
                .has_active_downloads()
                .expect("query active downloads")
        );
        store
            .finish_operation(operation_id, OperationStatus::Completed, None)
            .expect("complete operation");
        assert!(
            !store
                .has_active_downloads()
                .expect("query completed downloads")
        );
        assert!(
            store
                .finish_operation(operation_id, OperationStatus::Failed, Some("late"))
                .is_err()
        );
    }

    #[test]
    fn corrupt_databases_are_quarantined_before_a_clean_store_is_created() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let database_path = directory.path().join("odium.db");
        fs::write(&database_path, b"not a sqlite database").expect("write corrupt database");

        let result = LocalStore::open_resilient(&database_path).expect("recover database");
        let quarantined = result
            .quarantined_database
            .expect("corrupt database was quarantined");

        assert!(quarantined.exists());
        assert_eq!(
            result
                .store
                .load_preferences()
                .expect("load clean defaults"),
            Preferences::default()
        );
    }

    #[test]
    fn detected_game_snapshot_survives_reopening_the_database() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let database_path = directory.path().join("odium.db");
        let expected = DetectedGame {
            project_id: "miside".to_owned(),
            display_name: "MiSide".to_owned(),
            store: GameStore::Steam,
            store_game_id: "2527500".to_owned(),
            install_path: PathBuf::from(r"C:\Games\MiSide"),
            executable_path: PathBuf::from(r"C:\Games\MiSide\MiSideFull.exe"),
            launch_target: LaunchTarget::Uri("steam://rungameid/2527500".to_owned()),
            build_id: Some("16021524".to_owned()),
            signature_id: "miside-unity-layout-v1".to_owned(),
        };

        {
            let store = LocalStore::open(&database_path).expect("open database");
            store
                .replace_detected_games(std::slice::from_ref(&expected))
                .expect("persist detection snapshot");
        }

        let reopened = LocalStore::open(&database_path).expect("reopen database");
        assert_eq!(
            reopened
                .list_detected_games()
                .expect("load detection snapshot"),
            vec![expected]
        );
    }

    #[test]
    fn automatic_scan_replacement_preserves_verified_manual_game() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let manual = DetectedGame {
            project_id: "miside".to_owned(),
            display_name: "MiSide".to_owned(),
            store: GameStore::Manual,
            store_game_id: "manual:miside".to_owned(),
            install_path: PathBuf::from(r"D:\Games\MiSide"),
            executable_path: PathBuf::from(r"D:\Games\MiSide\MiSideFull.exe"),
            launch_target: LaunchTarget::Executable(PathBuf::from(
                r"D:\Games\MiSide\MiSideFull.exe",
            )),
            build_id: None,
            signature_id: "miside-unity-layout-v1".to_owned(),
        };

        store.save_manual_game(&manual).expect("save manual game");
        store
            .replace_detected_games(&[])
            .expect("replace automatic scan");

        assert_eq!(
            store.list_detected_games().expect("list detected games"),
            vec![manual]
        );
    }

    #[test]
    fn invalidated_manual_game_is_removed_from_the_snapshot() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = LocalStore::open(&directory.path().join("odium.db")).expect("open database");
        let manual = DetectedGame {
            project_id: "miside".to_owned(),
            display_name: "MiSide".to_owned(),
            store: GameStore::Manual,
            store_game_id: "manual:miside".to_owned(),
            install_path: PathBuf::from(r"D:\Games\MiSide"),
            executable_path: PathBuf::from(r"D:\Games\MiSide\MiSideFull.exe"),
            launch_target: LaunchTarget::Executable(PathBuf::from(
                r"D:\Games\MiSide\MiSideFull.exe",
            )),
            build_id: None,
            signature_id: "miside-steam-19029065".to_owned(),
        };
        store.save_manual_game(&manual).expect("save manual game");

        store
            .remove_manual_game("miside")
            .expect("remove invalid manual game");

        assert!(
            store
                .list_detected_games()
                .expect("list detected games")
                .is_empty()
        );
    }
}
