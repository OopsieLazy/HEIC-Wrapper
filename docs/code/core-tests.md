# `core/tests/corpus.rs` — the real-photo test

## What this file is

One `#[ignore]`d integration test that runs the whole `../HEIC` folder through
`convert_batch` and checks the result. It is ignored by default for two reasons:

1. The corpus is git-ignored personal data; CI cannot see it.
2. 316 photos in a debug build are slow. Run it with `--release` and `--ignored`.

## Line by line

**`let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../HEIC");`**
`CARGO_MANIFEST_DIR` is `core/`, so `../HEIC` points at the repo's corpus folder regardless
of the shell's current directory. `env!` is compile-time, no runtime lookup.

**`if !corpus.is_dir() { eprintln!("skipping..."); return; }`**
A checkout without the owner's photos is not a failure. The test prints why and passes.
CI stays green; a developer with the corpus gets the real check.

**`tempfile::tempdir()`** — output goes to a temp folder, never the Desktop. The test must
not litter the owner's machine or write into the repo.

**`ConvertOptions::with_format(OutputFormat::Jpeg)`** — the default path, q95 4:4:4.

**The progress closure** — prints every 50 files and the last one. `--nocapture` shows it;
without that flag the output is captured and only shown on failure.

**`assert!(report.files.len() >= 300)`** — guards against a scan that silently found a tiny
subset. The corpus has 316; 300 leaves room for a temporarily moved file without hiding a
real regression.

**`assert!(failures.is_empty())`** — a single corrupt real photo should be investigated, not
tolerated. If the corpus ever gains a genuinely broken file, the test should name it and the
exception should be deliberate.

**`assert_eq!(report.converted(), report.files.len())`** — every scanned file was written,
not skipped. A stale output folder would otherwise mask a failure.

**JPEG signature check**

```rust
assert_eq!(&bytes[..2], &[0xFF, 0xD8]);
```

A file that exists but is not a JPEG is the worst failure: it looks successful in Explorer
until opened. The first two bytes are the JPEG SOI marker.

**`assert!(bytes.len() > 100_000)`** — a real 24 MP JPEG is megabytes. A tiny file usually
means a header-only write or a truncated encode.

**`Jpeg::from_bytes(...)`** — parses the container with the same library that wrote it. If
the EXIF/ICC injection produced an invalid file, this fails.

**`jpeg.exif().is_some()` / `jpeg.icc_profile().is_some()`** — the two metadata promises.
Losing either is a user-visible regression (date/camera/GPS or washed-out colour).

**Final `eprintln!`** — prints files, seconds, MB out, and the batch folder. With
`--nocapture` this is the evidence line for the audit.

## What this test does not cover

- 10-bit/HDR, tiled/grid, or non-Apple HEIF — no fixtures in the corpus.
- A real rotated photo — every corpus file has EXIF orientation 1.
- mtime equality — implemented in code, not asserted here.
- Visual correctness in Windows Photos — Pillow/metadata checks are not a human eye.

Those gaps are listed in `docs/audits/2026-12-10-phase-1.md` and in `docs/05-testing.md`.
The test is deliberately honest about being a corpus smoke test, not a proof of every HEIF
variant.

## How to run it

```sh
cd core
cargo test --release --test corpus -- --ignored --nocapture
```

## Why not make it a normal test?

A normal test would fail on every clone without the owner's photos and would add minutes to
`cargo test`. The fast suite (16 unit tests) stays instant; the corpus test is run on
purpose, when the decoder or pipeline changes.
