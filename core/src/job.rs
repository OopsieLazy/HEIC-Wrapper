//! One file in, one file out, plus the batch loop that runs them in parallel.
//!
//! Failure policy: one bad file becomes one `Error` entry. It never stops the
//! batch and never takes down the process. That is enforced twice — normal
//! errors are returned as values, and a decoder panic is caught at the worker
//! boundary.

use crate::decode::decode_heic;
use crate::encode::encode_image;
use crate::options::ConvertOptions;
use crate::paths;
use crate::report::{BatchReport, FileOutcome, Progress};
use crate::scan::{self, ScannedFile};
use crate::Result;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Instant;

/// One planned conversion: where to read and where to write.
#[derive(Debug, Clone)]
struct Job {
    source: PathBuf,
    target: PathBuf,
}

/// Convert every HEIC file found under `inputs`.
///
/// The batch folder is the only place written to. If the scan finds nothing,
/// no folder is created and `batch_dir` points at `out_root`.
///
/// `progress` is called once per finished file, from one thread at a time, so a
/// UI callback can update widgets without its own locking.
pub fn convert_batch(
    inputs: &[PathBuf],
    out_root: &Path,
    opts: &ConvertOptions,
    progress: impl Fn(Progress) + Sync,
) -> Result<BatchReport> {
    let started = Instant::now();
    let scanned = scan::scan(inputs, Some(out_root));

    if scanned.files.is_empty() {
        return Ok(BatchReport {
            batch_dir: out_root.to_path_buf(),
            files: Vec::new(),
            elapsed: started.elapsed(),
            videos: scanned.videos,
            unreadable: scanned.unreadable,
        });
    }

    let batch_dir = paths::create_batch_dir(out_root)?;
    let jobs = plan_jobs(&scanned.files, &batch_dir, opts)?;
    let total = jobs.len();
    let threads = opts.workers.max(1).min(total);

    let mut collected: Vec<(usize, FileOutcome)> = Vec::with_capacity(total);
    let next = AtomicUsize::new(0);

    std::thread::scope(|scope| {
        let (sender, receiver) = mpsc::channel::<(usize, FileOutcome)>();

        for _ in 0..threads {
            let sender = sender.clone();
            let next = &next;
            let jobs = &jobs;
            scope.spawn(move || loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(index) else {
                    break;
                };

                // A panic must cost exactly one file. `catch_unwind` turns it
                // into an ordinary Error entry for this worker's current job.
                let source = job.source.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    convert_one(&job.source, &job.target, opts)
                }))
                .unwrap_or_else(|_| {
                    FileOutcome::error(
                        source,
                        "the decoder panicked on this file; it was skipped".to_string(),
                    )
                });

                if sender.send((index, outcome)).is_err() {
                    break;
                }
            });
        }
        drop(sender);

        // Workers run while this loop drains results. Progress is therefore
        // live, not a burst at the end.
        for (index, outcome) in receiver {
            let done = collected.len() + 1;
            progress(Progress {
                done,
                total,
                source: outcome.source.clone(),
                status: outcome.status,
            });
            collected.push((index, outcome));
        }
    });

    // Restore scan order before handing the report to the UI.
    collected.sort_by_key(|(index, _)| *index);
    let files = collected.into_iter().map(|(_, outcome)| outcome).collect();

    Ok(BatchReport {
        batch_dir,
        files,
        elapsed: started.elapsed(),
        videos: scanned.videos,
        unreadable: scanned.unreadable,
    })
}

/// Build one target path per file, mirroring subfolders and avoiding clashes.
fn plan_jobs(files: &[ScannedFile], batch_dir: &Path, opts: &ConvertOptions) -> Result<Vec<Job>> {
    let mut used = HashSet::new();
    let extension = opts.format.extension();
    let mut jobs = Vec::with_capacity(files.len());

    for file in files {
        let mut dir = batch_dir.to_path_buf();
        let parent = file.rel.parent().unwrap_or_else(|| Path::new(""));
        for component in parent.components() {
            if let Component::Normal(name) = component {
                // Sanitising each folder component is what stops `../` from a
                // phone upload becoming a real parent-directory write.
                dir.push(paths::sanitize_stem(&name.to_string_lossy()));
            }
        }

        let raw_stem = file
            .rel
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "image".to_string());
        let stem = paths::sanitize_stem(&raw_stem);
        let target = paths::unique_target(&dir, &stem, extension, &mut used);
        paths::ensure_within(batch_dir, &target)?;

        jobs.push(Job {
            source: file.source.clone(),
            target,
        });
    }

    Ok(jobs)
}

/// Convert one file. Public so the phone server can reuse it file by file.
///
/// Order matters: size check, exists check, read, decode, encode, write, then
/// copy the date. The size check happens before `fs::read` so a hostile 10 GB
/// file never becomes a 10 GB allocation.
pub fn convert_one(source: &Path, target: &Path, opts: &ConvertOptions) -> FileOutcome {
    let started = Instant::now();
    let source_owned = source.to_path_buf();

    let meta = match std::fs::metadata(source) {
        Ok(meta) => meta,
        Err(error) => {
            return FileOutcome::error(
                source_owned,
                format!("could not read file details: {error}"),
            )
        }
    };
    let bytes_in = meta.len();

    if bytes_in > opts.max_file_bytes {
        return FileOutcome::error(
            source_owned,
            format!(
                "file is {bytes_in} bytes, over the {}-byte limit",
                opts.max_file_bytes
            ),
        );
    }

    if target.exists() && !opts.overwrite {
        return FileOutcome::skipped(source_owned, target.to_path_buf(), bytes_in);
    }

    let bytes = match std::fs::read(source) {
        Ok(bytes) => bytes,
        Err(error) => {
            return FileOutcome::error(source_owned, format!("could not open file: {error}"))
        }
    };

    let decoded = match decode_heic(source, &bytes, opts) {
        Ok(decoded) => decoded,
        Err(error) => return FileOutcome::error(source_owned, error.to_string()),
    };
    // Release the compressed bytes before encoding. At 48 MP the RGBA frame
    // is already large; holding the HEIC too is wasted memory.
    drop(bytes);

    let encoded = match encode_image(source, &decoded, opts.format, opts.quality()) {
        Ok(encoded) => encoded,
        Err(error) => return FileOutcome::error(source_owned, error.to_string()),
    };
    let bytes_out = encoded.len() as u64;

    if let Err(error) = paths::write_atomic(target, &encoded) {
        return FileOutcome::error(source_owned, error.to_string());
    }

    let mut outcome = FileOutcome::ok(
        source_owned,
        target.to_path_buf(),
        bytes_in,
        bytes_out,
        started.elapsed(),
    );

    // The photo is already safe on disk. A timestamp failure is a warning,
    // never a reason to report the conversion as failed.
    if let Err(error) = crate::meta::copy_mtime(source, target) {
        outcome = outcome.with_note(format!(
            "converted, but the original date was not copied: {error}"
        ));
    }

    outcome
}
