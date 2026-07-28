//! Structured, privacy-aware logging for Odium desktop applications.

use std::path::Path;

use regex::{Regex, RegexBuilder};
use thiserror::Error;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{Builder as RollingBuilder, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt;
use tracing_subscriber::util::SubscriberInitExt;

pub struct LoggingGuard {
    _worker: WorkerGuard,
}

#[derive(Debug, Error)]
pub enum LoggingError {
    #[error("log klasörü veya dönen log dosyası oluşturulamadı: {0}")]
    CreateAppender(String),
    #[error("global log abonesi kurulamadı: {0}")]
    InstallSubscriber(String),
    #[error("kişisel veri maskeleme deseni oluşturulamadı")]
    InvalidRedactionPattern(#[source] regex::Error),
}

#[derive(Debug, Clone)]
pub struct LogRedactor {
    home_pattern: Regex,
}

impl LogRedactor {
    /// Builds a case-insensitive home-directory redactor.
    ///
    /// # Errors
    ///
    /// Returns [`LoggingError`] if the generated regular expression cannot be
    /// compiled.
    pub fn new(user_home: &str) -> Result<Self, LoggingError> {
        let trimmed = user_home.trim_end_matches(['\\', '/']);
        let native = regex::escape(trimmed);
        let forward = regex::escape(&trimmed.replace('\\', "/"));
        let home_pattern = RegexBuilder::new(&format!("(?:{native}|{forward})"))
            .case_insensitive(true)
            .build()
            .map_err(LoggingError::InvalidRedactionPattern)?;

        Ok(Self { home_pattern })
    }

    #[must_use]
    pub fn redact(&self, message: &str) -> String {
        self.home_pattern
            .replace_all(message, "<USER_HOME>")
            .into_owned()
    }
}

/// Installs daily JSON logging with a fourteen-file retention window.
///
/// The returned guard must live for the entire process so queued records are
/// flushed before exit.
///
/// # Errors
///
/// Returns [`LoggingError`] when the appender cannot be created or another
/// global tracing subscriber was already installed.
pub fn init_json_logging(log_directory: &Path) -> Result<LoggingGuard, LoggingError> {
    let appender = RollingBuilder::new()
        .rotation(Rotation::DAILY)
        .filename_prefix("odium-launcher")
        .filename_suffix("jsonl")
        .max_log_files(14)
        .build(log_directory)
        .map_err(|error| LoggingError::CreateAppender(error.to_string()))?;
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let filter = EnvFilter::try_from_env("ODIUM_LOG").unwrap_or_else(|_| {
        EnvFilter::new("warn,odium_launcher_lib=info,odium_data=info,odium_logging=info")
    });

    fmt()
        .json()
        .with_ansi(false)
        .with_current_span(true)
        .with_span_list(true)
        .with_env_filter(filter)
        .with_writer(writer)
        .finish()
        .try_init()
        .map_err(|error| LoggingError::InstallSubscriber(error.to_string()))?;

    Ok(LoggingGuard { _worker: guard })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{LogRedactor, init_json_logging};

    #[test]
    fn personal_windows_paths_are_masked_in_log_messages() {
        let redactor = LogRedactor::new(r"C:\Users\Hasan").expect("build redactor");
        let message = concat!(
            r"scan failed at C:\Users\Hasan\AppData\Local\Odium\odium.db; ",
            "retry from C:/Users/Hasan/Downloads/package.zip"
        );

        let redacted = redactor.redact(message);

        assert_eq!(
            redacted,
            concat!(
                r"scan failed at <USER_HOME>\AppData\Local\Odium\odium.db; ",
                "retry from <USER_HOME>/Downloads/package.zip"
            )
        );
        assert!(!redacted.to_lowercase().contains("hasan"));
    }

    #[test]
    fn structured_records_are_flushed_to_the_rotating_json_file() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let guard = init_json_logging(directory.path()).expect("initialize logging");

        tracing::info!(
            target: "odium_launcher_lib::lifecycle",
            storage = "sqlite",
            "lifecycle initialized"
        );
        drop(guard);

        let log_path = fs::read_dir(directory.path())
            .expect("read log directory")
            .next()
            .expect("log file exists")
            .expect("read log file")
            .path();
        let contents = fs::read_to_string(log_path).expect("read log contents");

        assert!(contents.contains("\"storage\":\"sqlite\""), "{contents}");
        assert!(contents.contains("lifecycle initialized"), "{contents}");
    }
}
