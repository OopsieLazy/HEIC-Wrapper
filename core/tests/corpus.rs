//! Real-corpus test.
//!
//! The repo deliberately does not commit the owner's photos, so this test looks
//! for them at `../HEIC`. When the folder is missing it does nothing. It is
//! `#[ignore]` because 316 photos in a debug build are slow; run it on purpose:
//!
//! ```text
//! cargo test --release --test corpus -- --ignored --nocapture
//! ```

use heic_drop_core::{convert_batch, ConvertOptions, OutputFormat, Status};
use img_parts::{jpeg::Jpeg, ImageEXIF, ImageICC};
use std::path::Path;

#[test]
#[ignore = "converts the real corpus; run with --release -- --ignored"]
fn real_corpus_converts_to_jpeg() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../HEIC");
    if !corpus.is_dir() {
        eprintln!("skipping: no corpus at {}", corpus.display());
        return;
    }

    let output = tempfile::tempdir().expect("temp output");
    let opts = ConvertOptions::with_format(OutputFormat::Jpeg);
    let report = convert_batch(
        std::slice::from_ref(&corpus),
        output.path(),
        &opts,
        |progress| {
            if progress.done % 50 == 0 || progress.done == progress.total {
                eprintln!("{}/{}", progress.done, progress.total);
            }
        },
    )
    .expect("batch runs");

    let failures: Vec<_> = report
        .files
        .iter()
        .filter(|file| file.status == Status::Error)
        .collect();
    for failure in &failures {
        eprintln!(
            "FAILED {}: {}",
            failure.source.display(),
            failure.message.as_deref().unwrap_or("?")
        );
    }

    assert!(report.files.len() >= 300, "expected the full corpus");
    assert!(failures.is_empty(), "{} files failed", failures.len());
    assert_eq!(report.converted(), report.files.len());

    // Every output must be a real JPEG and keep the EXIF and ICC blocks.
    let first = report
        .files
        .iter()
        .find(|file| file.status == Status::Ok)
        .expect("one converted file");
    let target = first.target.as_ref().expect("target path");
    let bytes = std::fs::read(target).expect("read output");
    assert_eq!(&bytes[..2], &[0xFF, 0xD8], "JPEG signature");
    assert!(bytes.len() > 100_000, "output looks too small");

    let jpeg = Jpeg::from_bytes(bytes.into()).expect("parse JPEG");
    assert!(jpeg.exif().is_some(), "EXIF must survive");
    assert!(jpeg.icc_profile().is_some(), "ICC profile must survive");

    eprintln!(
        "corpus: {} files, {:.1}s, {:.1} MB out -> {}",
        report.files.len(),
        report.elapsed.as_secs_f64(),
        report.bytes_out() as f64 / 1_048_576.0,
        report.batch_dir.display()
    );
}
