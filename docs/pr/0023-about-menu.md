# feat: add an About version item to the menu

**Branch:** `feat/0023-about-menu` -> `main`
**Merge method:** squash (message: [0023-about-menu.merge.txt](0023-about-menu.merge.txt))
**Review round:** 1

## Summary

- Add `About Drop Station <version>` to the native title-bar menu.
- Handle it in Rust with a native info dialog: app/version, purpose, no cloud/telemetry,
  MIT licence.
- Keep the 300 x 210 widget unchanged; no page state or new permission needed.

## Why

Closes audit L4 from `docs/audits/2026-12-14-full-build.md` and covers the Phase 5
"version string, About panel" item with the installed dialog plugin.

## Testing

- [x] `cargo fmt --all -- --check` (`app/src-tauri`).
- [x] `cargo clippy --all-targets -- -D warnings` (`app/src-tauri`).
- [x] `cargo test` (`app/src-tauri`): 15 passed.
- [x] Release exe launched; native menu shows `About Drop Station 0.1.0` and opens the
      info dialog with the expected text (closed afterwards).

## Security audit

```
Security audit - 2026-12-17 (About menu)
Secrets:      no secrets added; version is compile-time metadata
Dependencies: none added (uses existing tauri-plugin-dialog Rust API)
Injection:    dialog text is a static format string with compile-time version
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry; dialog only states no-cloud/no-telemetry
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — one menu item and native dialog; rollback: revert the commit.
