#![forbid(unsafe_code)]
//! HEIC Drop conversion core.
//!
//! This crate knows nothing about windows, buttons or HTTP. It takes paths in,
//! writes image files out, and returns a report. The desktop app and the phone
//! upload server both call the same [`convert_batch`], so a picture converted
//! from a phone is byte-for-byte the same job as one converted from a folder.
//!
//! The public surface is deliberately small:
//!
//! - [`ConvertOptions`] and [`OutputFormat`] describe one batch.
//! - [`scan`] finds HEIC/HEIF files and ignores videos.
//! - [`convert_batch`] converts everything and returns a [`report::BatchReport`].
//! - [`paths::output_root`] and [`paths::create_batch_dir`] decide where files go.

mod decode;
mod encode;
mod job;
mod meta;

pub mod options;
pub mod paths;
pub mod report;
pub mod scan;

pub use decode::decode_heic;
pub use encode::encode_image;
pub use job::{convert_batch, convert_one};
pub use options::{ConvertOptions, OutputFormat};
pub use report::{BatchReport, FileOutcome, Progress, Status};
pub use scan::{scan, ScannedFile};

use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Every failure the core can produce.
///
/// Errors carry the path they happened on. That matters for a batch: the UI can
/// say "IMG_0042.HEIC: this file is corrupt" instead of a bare "decode failed".
#[derive(Debug, Error)]
pub enum CoreError {
    /// Reading the source file failed.
    #[error("could not read {path}: {source}")]
    Read {
        /// File we tried to read.
        path: PathBuf,
        /// Operating-system reason.
        #[source]
        source: io::Error,
    },

    /// Writing the output file failed.
    #[error("could not write {path}: {source}")]
    Write {
        /// File we tried to write.
        path: PathBuf,
        /// Operating-system reason.
        #[source]
        source: io::Error,
    },

    /// The file is larger than the configured cap.
    #[error("{path} is {size} bytes, over the {limit}-byte limit")]
    TooLarge {
        /// File that was rejected.
        path: PathBuf,
        /// Actual size on disk.
        size: u64,
        /// Configured maximum.
        limit: u64,
    },

    /// The bytes are not a HEIC/HEIF file we can decode.
    #[error("not a HEIC/HEIF file: {0}")]
    NotHeic(PathBuf),

    /// The decoder rejected the file. Usually a corrupt or hostile file.
    #[error("could not decode {path}: {message}")]
    Decode {
        /// File that failed.
        path: PathBuf,
        /// Decoder message, kept short for the UI.
        message: String,
    },

    /// The encoder rejected the pixels. This is a bug, not bad user input.
    #[error("could not encode {path}: {message}")]
    Encode {
        /// File being written.
        path: PathBuf,
        /// Encoder message.
        message: String,
    },

    /// We could not find a Desktop folder to write to.
    #[error("no Desktop folder found; pass an output folder explicitly")]
    NoDesktop,

    /// A path would escape the batch folder.
    #[error("unsafe output path: {0}")]
    UnsafePath(PathBuf),
}

/// Shorthand used across the crate.
pub type Result<T> = std::result::Result<T, CoreError>;
