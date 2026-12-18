# fix: keep app crate clean on Rust 1.100 Clippy

**Branch:** `fix/0025-stable-rust-atomic` -> `main`
**Merge method:** squash (message: [0025-stable-rust-atomic.merge.txt](0025-stable-rust-atomic.merge.txt))
**Review round:** 1

## Summary

- Allow the deprecated `AtomicU64::fetch_update` calls in `app/src-tauri/src/lan.rs`
  with narrow `#[allow(deprecated)]` attributes and an MSRV comment.
- Document the CI failure in `docs/audits/2026-12-17-stable-rust-1-100.md` and update
  the changelog and `docs/code/app-lan.md`.

## Why

The CI `app` job runs `cargo clippy --all-targets -- -D warnings` on current stable
Rust 1.100.1, which renamed `fetch_update` to `try_update` and deprecates the old name.
The replacement is stable only since Rust 1.95 while the app crate declares
`rust-version = "1.88"`.

## Testing

- [x] `cargo +1.100.1 fmt --all -- --check` (`app/src-tauri`, `core`): clean.
- [x] `cargo +1.100.1 clippy --all-targets -- -D warnings` (`app/src-tauri`, `core`): clean.
- [x] `cargo +1.100.1 test` (`app/src-tauri`): 15 passed, 0 failed.

## Security audit

```
Security audit - 2026-12-17 (stable Rust 1.100 Clippy)
Secrets:      no secrets added
Dependencies: no dependency change
Injection:    no code path change; only deprecation attributes
Auth:         no server behaviour change
DoS:          upload file/byte caps unchanged and tested
Privacy:      no telemetry or logging change
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — two lint suppression attributes only. Rollback: revert the commit.
