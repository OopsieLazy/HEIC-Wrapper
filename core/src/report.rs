//! The result of a batch, in a shape the UI can draw directly.
//!
//! One [`FileOutcome`] per input file. The list is ordered exactly like the
//! scan (relative path, case-insensitive), not in completion order, so the
//! window does not jump around while files finish.

use std::path::PathBuf;
use std::time::Duration;

/// How one file ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Converted and written.
    Ok,
    /// Target already existed and `overwrite` was off.
    Skipped,
    /// Something went wrong; see `message`.
    Error,
}

impl Status {
    /// Short lowercase word for logs and the CLI.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "converted",
            Status::Skipped => "skipped",
            Status::Error => "failed",
        }
    }
}

/// What happened to one file.
#[derive(Debug, Clone)]
pub struct FileOutcome {
    /// Input file.
    pub source: PathBuf,
    /// Output file, when one was written.
    pub target: Option<PathBuf>,
    /// Result.
    pub status: Status,
    /// Error detail, or a non-fatal warning such as "date not copied".
    pub message: Option<String>,
    /// Size of the source in bytes.
    pub bytes_in: u64,
    /// Size of the output in bytes.
    pub bytes_out: u64,
    /// Time spent on this file.
    pub elapsed: Duration,
}

impl FileOutcome {
    /// A successful conversion.
    pub fn ok(
        source: PathBuf,
        target: PathBuf,
        bytes_in: u64,
        bytes_out: u64,
        elapsed: Duration,
    ) -> Self {
        Self {
            source,
            target: Some(target),
            status: Status::Ok,
            message: None,
            bytes_in,
            bytes_out,
            elapsed,
        }
    }

    /// A file left alone because the target already existed.
    pub fn skipped(source: PathBuf, target: PathBuf, bytes_in: u64) -> Self {
        Self {
            source,
            target: Some(target),
            status: Status::Skipped,
            message: Some("already exists".to_string()),
            bytes_in,
            bytes_out: 0,
            elapsed: Duration::ZERO,
        }
    }

    /// A file that could not be converted.
    pub fn error(source: PathBuf, message: String) -> Self {
        Self {
            source,
            target: None,
            status: Status::Error,
            message: Some(message),
            bytes_in: 0,
            bytes_out: 0,
            elapsed: Duration::ZERO,
        }
    }

    /// Attach a warning without changing the status.
    pub fn with_note(mut self, note: String) -> Self {
        self.message = Some(note);
        self
    }
}

/// The whole batch.
#[derive(Debug, Clone)]
pub struct BatchReport {
    /// Timestamped folder that holds the outputs.
    pub batch_dir: PathBuf,
    /// One entry per scanned file, in scan order.
    pub files: Vec<FileOutcome>,
    /// Wall-clock time for the run.
    pub elapsed: Duration,
    /// Live Photo clips ignored during the scan.
    pub videos: usize,
    /// Entries the scanner could not read.
    pub unreadable: usize,
}

impl BatchReport {
    /// Number of files converted.
    pub fn converted(&self) -> usize {
        self.files
            .iter()
            .filter(|file| file.status == Status::Ok)
            .count()
    }

    /// Number of files skipped because they already existed.
    pub fn skipped(&self) -> usize {
        self.files
            .iter()
            .filter(|file| file.status == Status::Skipped)
            .count()
    }

    /// Number of files that failed.
    pub fn failed(&self) -> usize {
        self.files
            .iter()
            .filter(|file| file.status == Status::Error)
            .count()
    }

    /// Total bytes written.
    pub fn bytes_out(&self) -> u64 {
        self.files.iter().map(|file| file.bytes_out).sum()
    }
}

/// A live progress event, sent once per finished file.
#[derive(Debug, Clone)]
pub struct Progress {
    /// Files finished so far, including this one.
    pub done: usize,
    /// Files in the batch.
    pub total: usize,
    /// File that just finished.
    pub source: PathBuf,
    /// What happened to it.
    pub status: Status,
}
