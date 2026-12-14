# Audit — current stable Rust compatibility (2026-12-14)

## Scope

GitHub Actions runs the latest stable Rust, which is newer than the local compiler. PR #1
failed its Linux and Windows Clippy jobs because newer stable Rust reports two deprecated
`filetime` calls as errors and adds a lint for `chunks_exact(4)`.

## Findings and changes

### S1 — Deprecated file timestamp crate API (fixed)

`filetime::FileTime::from_last_modification_time` and
`filetime::set_file_mtime` are deprecated in the dependency version resolved by CI. Replace
them with `std::fs::Metadata::modified`, `FileTimes`, and `OpenOptions::set_times`. This
removes the direct `filetime` dependency from `core/`; the app lockfile may still contain
`filetime` as a transitive dependency of another crate.

The target is opened for writing without truncation. Timestamp failure remains a
best-effort warning, so a filesystem limitation does not fail an otherwise successful
conversion.

### S2 — New Clippy fixed-chunk lint (fixed)

`rgba.chunks_exact(4)` relied on a runtime-sized slice for a format whose pixel shape is
known. Use `rgba.as_chunks::<4>()`, and assert that the remainder is empty in debug builds.
The byte count is already checked by the decoder. This retains the existing RGB output and
makes the four-byte pixel shape explicit to the compiler.

## Security and compatibility

- No new dependency or network path.
- No change to upload handling, destination paths, or image bytes.
- The standard-library APIs are available within the project's declared Rust MSRV.
- Gitleaks is unavailable locally; the changed source and docs were manually reviewed.

## Verification

- `cargo fmt --manifest-path core/Cargo.toml -- --check`: clean.
- `cargo test --manifest-path core/Cargo.toml`: 17 passed, 0 failed.
- `cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings`: clean on
  local Rust 1.96.
- App tests and Clippy: clean.
- GitHub Actions on PR #1: the Windows and Ubuntu Rust jobs pass on the hosted stable
  compiler. The security job fails because Dependency Graph is disabled for this repository;
  the owner must enable it in repository settings. The guardrail job fails until the owner
  reviews the guarded files and adds `guardrails-reviewed`.

## Residual items

PR #1 requires the owner to enable Dependency Graph, review guarded files and add the
`guardrails-reviewed` label. Those are repository-owner actions, not code findings.
Real-phone upload (A2) remains open.
