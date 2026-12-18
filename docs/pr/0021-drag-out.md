# feat: add native drag-out for result rows

**Branch:** `feat/0021-drag-out` -> `main`
**Merge method:** squash (message: [0021-drag-out.merge.txt](0021-drag-out.merge.txt))
**Review round:** 1

## Summary

- Add the `drag` 2.2 crate and a validated `start_drag` Tauri command in
  `app/src-tauri/src/dnd.rs`.
- Pointer-dragging an `OK` / `SKIP` result row past 6 px starts a native **copy** OS drag
  with a compiled-in preview icon; normal click still reveals the file.
- Reject empty/oversized lists, relative paths, directories, missing files, quotes and
  control characters in Rust before the OS sees them.
- Keep **S**, **C**, **Open** and row click as always-available fallbacks.

## Why

Closes audit H1 from `docs/audits/2026-12-14-full-build.md` and implements the Phase 2
drag-out requirement in ADR-0009. ADR-0012 records the dependency choice and copy-only
behaviour.

## Testing

- [x] `cargo fmt --all -- --check` (`app/src-tauri`).
- [x] `cargo clippy --all-targets -- -D warnings` (`app/src-tauri`).
- [x] `cargo test` (`app/src-tauri`): 14 passed on this pass (15 in the combined tree
      with PR 0022's cleanup test), including 6 drag path validation tests.
- [x] `cargo audit` (`app/src-tauri`): no vulnerabilities; 4 transitive unmaintained
      warnings allowed, none introduced by `drag`.
- [x] `npm run build` and `npm audit --omit=dev`: clean.
- [x] `npm run tauri build -- --no-bundle` release exe built and launched.
- [x] Manual Windows drop verified: result row copied to an Explorer folder and to the
      Desktop, batch copy remained; test files/batches removed. Details in the audit.
- [ ] Manual Linux drag session (Ubuntu CI compiles and runs unit tests only).

## Security audit

```
Security audit - 2026-12-17 (drag-out)
Secrets:      no secrets added; preview icon is a compiled-in PNG
Dependencies: drag 2.2.0 added (Apache-2.0 OR MIT, CrabNebula, ~384k downloads, active);
              cargo audit has no vulnerability; 4 pre-existing transitive unmaintained
              warnings allowed
Injection:    no shell or command string from paths; validate_drag_paths rejects quotes,
              control chars, relative paths, non-files, over 20 paths before OS call
Auth:         no server change; command is behind the Tauri invoke allow-list
DoS:          drag path count capped at 20; no file bytes read for drag
Privacy:      no telemetry; no logs of paths
Threat model: docs/06-security.md updated with drag command controls
Blocking findings: none; manual real-drop verification remains tracked
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **medium** — adds one platform integration crate and native drag gesture; if a
  platform misbehaves, revert the commit and the `S` / `C` / `Open` fallbacks still work.
  Rollback: revert the squash commit.
