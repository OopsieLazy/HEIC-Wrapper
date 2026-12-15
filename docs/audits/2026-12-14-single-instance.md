# 2026-12-14 — single-instance guard

**Branch:** `feat/0016-single-instance`
**Addresses:** audit M5 (`docs/audits/2026-12-14-full-build.md`).

## What changed

- `app/src-tauri/Cargo.toml`: added `tauri-plugin-single-instance = "2"` (official Tauri
  plugin, MIT/Apache-2.0, resolved 2.5.5 in `Cargo.lock`).
- `app/src-tauri/src/lib.rs`: registers the plugin first. A second launch focuses and
  shows the existing window, then exits; it does not start a second phone server or
  create a second temp folder.

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` pass in `app/src-tauri`.
- Release build succeeded.
- Live check: launched first instance (PID 24796), launched second (PID 24364); second
  exited with code 0 within a few seconds, only one `heic-drop-app` process remained, and
  closing the first removed it.

## Findings

1. **New dependency:** `tauri-plugin-single-instance` is maintained by the Tauri
   organisation alongside the framework; it adds no network surface. `Cargo.lock` is
   updated and committed.
2. **Focusing a minimised window:** the handler calls `show()` and `set_focus()`; it
   does not call `unminimize()`, so a minimised window may stay minimised on some
   platforms. Acceptable for now; can be added if observed.

## Not done

- No Linux run; the plugin supports Windows, macOS and Linux, CI compiles Linux with
  the existing app checks once the CI PR lands (the app job currently runs Windows only).
