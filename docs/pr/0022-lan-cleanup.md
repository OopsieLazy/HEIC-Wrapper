# fix: clean every phone upload run folder on exit

**Branch:** `fix/0022-lan-cleanup` -> `main`
**Merge method:** squash (message: [0022-lan-cleanup.merge.txt](0022-lan-cleanup.merge.txt))
**Review round:** 1

## Summary

- Track every phone upload run folder created in the app session, not only the latest.
- On clean exit remove all tracked run folders.
- Add a unit test that removes multiple run folders and checks both disappear.

## Why

Closes audit L7 from `docs/audits/2026-12-14-full-build.md`: a quick Stop → Start
overwrote the remembered folder, leaving the previous run's staging copies until the
24-hour sweep.

## Testing

- [x] `cargo fmt --all -- --check` (`app/src-tauri`).
- [x] `cargo clippy --all-targets -- -D warnings` (`app/src-tauri`).
- [x] `cargo test` (`app/src-tauri`): 15 passed, including the new cleanup test.

## Security audit

```
Security audit - 2026-12-17 (LAN cleanup)
Secrets:      no secrets added
Dependencies: none added
Injection:    no new input path; no shell/HTML changes
Auth:         server routes and caps unchanged
DoS:          cleanup only reduces leftover temp files
Privacy:      every session run folder is removed on clean exit; crash sweep unchanged
Threat model: docs/06-security.md updated for all-session cleanup
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — only exit cleanup bookkeeping; rollback is reverting the commit.
