//! Structured, privacy-aware logging for Odium desktop applications.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::Local;
use regex::{Regex, RegexBuilder};
use thiserror::Error;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt;
use tracing_subscriber::util::SubscriberInitExt;

const DEFAULT_MAX_LOG_BYTES: u64 = 5 * 1024 * 1024;
const DEFAULT_MAX_LOG_FILES: usize = 14;

pub struct LoggingGuard {
    _worker: WorkerGuard,
}

#[derive(Debug, Error)]
pub enum LoggingError {
    #[error("log directory or rolling log file could not be created: {0}")]
    CreateAppender(#[source] io::Error),
    #[error("global log subscriber could not be installed: {0}")]
    InstallSubscriber(String),
    #[error("personal-data redaction pattern could not be created")]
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
        let json_native = regex::escape(&trimmed.replace('\\', r"\\"));
        let forward = regex::escape(&trimmed.replace('\\', "/"));
        let home_pattern = RegexBuilder::new(&format!("(?:{json_native}|{native}|{forward})"))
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

struct PrivacyRollingWriter {
    directory: PathBuf,
    redactor: LogRedactor,
    max_bytes: u64,
    max_files: usize,
    current_date: String,
    current_part: u32,
    current_size: u64,
    file: File,
    pending: Vec<u8>,
}

impl PrivacyRollingWriter {
    fn new(
        directory: &Path,
        redactor: LogRedactor,
        max_bytes: u64,
        max_files: usize,
    ) -> io::Result<Self> {
        fs::create_dir_all(directory)?;
        let current_date = current_local_date();
        let current_part = latest_part(directory, &current_date)?.unwrap_or(0);
        let file = open_log_file(directory, &current_date, current_part)?;
        let mut writer = Self {
            directory: directory.to_path_buf(),
            redactor,
            max_bytes,
            max_files,
            current_date,
            current_part,
            current_size: 0,
            file,
            pending: Vec::new(),
        };
        writer.current_size = writer.file.metadata()?.len();
        if writer.current_size >= writer.max_bytes && writer.current_size > 0 {
            writer.rotate()?;
        }
        writer.cleanup_old_files()?;
        Ok(writer)
    }

    fn write_pending_line(&mut self, line: &[u8]) -> io::Result<()> {
        let redacted = self.redactor.redact(&String::from_utf8_lossy(line));
        let bytes = redacted.as_bytes();
        let today = current_local_date();
        if today != self.current_date {
            self.current_date = today;
            self.current_part = 0;
            self.replace_file()?;
        } else if self.current_size > 0
            && self.current_size.saturating_add(bytes.len() as u64) > self.max_bytes
        {
            self.rotate()?;
        }

        self.file.write_all(bytes)?;
        self.current_size = self.current_size.saturating_add(bytes.len() as u64);
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        self.current_part = self.current_part.saturating_add(1);
        self.replace_file()
    }

    fn replace_file(&mut self) -> io::Result<()> {
        self.file.flush()?;
        self.file = open_log_file(&self.directory, &self.current_date, self.current_part)?;
        self.current_size = self.file.metadata()?.len();
        self.cleanup_old_files()
    }

    fn cleanup_old_files(&self) -> io::Result<()> {
        let mut files = fs::read_dir(&self.directory)?
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("odium-launcher.")
                    && entry.file_name().to_string_lossy().ends_with(".jsonl")
            })
            .collect::<Vec<_>>();
        files.sort_by_key(|entry| {
            (
                entry
                    .metadata()
                    .and_then(|metadata| metadata.modified())
                    .ok(),
                entry.file_name(),
            )
        });
        let remove_count = files.len().saturating_sub(self.max_files);
        for entry in files.into_iter().take(remove_count) {
            fs::remove_file(entry.path())?;
        }
        Ok(())
    }
}

impl Write for PrivacyRollingWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.pending.extend_from_slice(buffer);
        while let Some(newline) = self.pending.iter().position(|byte| *byte == b'\n') {
            let line = self.pending.drain(..=newline).collect::<Vec<_>>();
            self.write_pending_line(&line)?;
        }
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.pending.is_empty() {
            let pending = std::mem::take(&mut self.pending);
            self.write_pending_line(&pending)?;
        }
        self.file.flush()
    }
}

fn current_local_date() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn log_file_name(date: &str, part: u32) -> String {
    format!("odium-launcher.{date}.{part:03}.jsonl")
}

fn open_log_file(directory: &Path, date: &str, part: u32) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join(log_file_name(date, part)))
}

fn latest_part(directory: &Path, date: &str) -> io::Result<Option<u32>> {
    let prefix = format!("odium-launcher.{date}.");
    let mut latest = None;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Some(part) = name
            .strip_prefix(&prefix)
            .and_then(|value| value.strip_suffix(".jsonl"))
            .and_then(|value| value.parse::<u32>().ok())
        else {
            continue;
        };
        latest = Some(latest.map_or(part, |current: u32| current.max(part)));
    }
    Ok(latest)
}

/// Installs size-bounded daily JSON logging with a fourteen-file retention
/// window and pipeline-wide personal path redaction.
///
/// The returned guard must live for the entire process so queued records are
/// flushed before exit.
///
/// # Errors
///
/// Returns [`LoggingError`] when the appender cannot be created or another
/// global tracing subscriber was already installed.
pub fn init_json_logging(
    log_directory: &Path,
    redactor: LogRedactor,
) -> Result<LoggingGuard, LoggingError> {
    let appender = PrivacyRollingWriter::new(
        log_directory,
        redactor,
        DEFAULT_MAX_LOG_BYTES,
        DEFAULT_MAX_LOG_FILES,
    )
    .map_err(LoggingError::CreateAppender)?;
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
    use std::io::Write;

    use super::{LogRedactor, PrivacyRollingWriter, init_json_logging};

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
    fn structured_pipeline_redacts_paths_before_flushing_json() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let redactor = LogRedactor::new(r"C:\Users\Hasan").expect("build redactor");
        let guard =
            init_json_logging(directory.path(), redactor).expect("initialize structured logging");

        tracing::info!(
            target: "odium_launcher_lib::lifecycle",
            storage = "sqlite",
            path = r"C:\Users\Hasan\AppData\Local\Odium\odium.db",
            "lifecycle initialized"
        );
        drop(guard);

        let contents = fs::read_dir(directory.path())
            .expect("read log directory")
            .map(|entry| fs::read_to_string(entry.expect("log entry").path()).expect("read log"))
            .collect::<String>();

        assert!(contents.contains("\"storage\":\"sqlite\""), "{contents}");
        assert!(contents.contains("<USER_HOME>"), "{contents}");
        assert!(!contents.to_lowercase().contains("hasan"), "{contents}");
    }

    #[test]
    fn writer_rotates_at_the_size_limit_and_keeps_only_the_newest_files() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let redactor = LogRedactor::new(r"C:\Users\Hasan").expect("build redactor");
        let mut writer =
            PrivacyRollingWriter::new(directory.path(), redactor, 48, 3).expect("build writer");

        for index in 0..8 {
            writeln!(writer, "record-{index:02}-with-fixed-payload").expect("write record");
        }
        writer.flush().expect("flush writer");

        let files = fs::read_dir(directory.path())
            .expect("read log directory")
            .collect::<Result<Vec<_>, _>>()
            .expect("read entries");
        assert_eq!(files.len(), 3);
        assert!(
            files
                .iter()
                .all(|entry| entry.metadata().expect("metadata").len() <= 48)
        );
    }
}
