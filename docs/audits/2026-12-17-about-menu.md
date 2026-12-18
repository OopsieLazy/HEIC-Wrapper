# 2026-12-17 — About menu item with version

**Branch:** `feat/0023-about-menu`
**Addresses:** audit L4 (`docs/audits/2026-12-14-full-build.md`).

## What changed

- `app/src-tauri/src/lib.rs`: `build_menu` adds an `About Drop Station <version>` item
  using `env!("CARGO_PKG_VERSION")` (stays in step with `Cargo.toml`). `on_menu_event`
  handles `about` in Rust with a native info dialog from the already-installed dialog
  plugin: app name/version, one-line purpose, "No cloud, no telemetry. MIT licence."
  The page receives no `menu-action` for it.
- Docs: `docs/08-design.md` menu block/id list, `docs/code/app-lib.md`,
  `app/README.md`, `CHANGELOG.md`.

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`: clean/passed (15 tests).
- Release build launched and the native menu opened; `About Drop Station 0.1.0` was
  visible and opened the native info dialog with the expected version/no-cloud text.
  Test dialog closed afterwards.

## Findings

1. **Version source:** the label reads `env!("CARGO_PKG_VERSION")`, which Cargo fills
   from `app/src-tauri/Cargo.toml` (`0.1.0`). `tauri.conf.json` also says `0.1.0`; a
   future version bump must update both, as Tauri normally requires.
2. **Dialog parent:** the dialog is opened from the app handle without a parent window;
   on Windows it may appear behind other windows if the app is not focused. This is a
   low-impact cosmetic issue; the menu itself requires the app focused.

## Not done

- No separate in-window About panel; the native info dialog satisfies the Phase 5
  "About panel" note without growing the 300 × 210 widget.
