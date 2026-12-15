# feat: add a single-instance guard

**Branch:** `feat/0016-single-instance` -> `main`
**Merge method:** squash (message: [0016-single-instance.merge.txt](0016-single-instance.merge.txt))
**Review round:** 1

## Summary

- Add official `tauri-plugin-single-instance` and focus the existing window when a
  second copy is launched.
- Prevents two copies from competing for port 80/8080 and upload temp folders.

## Why

Addresses audit finding M5 from `docs/audits/2026-12-14-full-build.md`.

## Testing

- [x] App fmt, clippy, tests pass.
- [x] Release build succeeded; second launch exited 0 and only one process stayed alive.
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (single instance)
Secrets:      no secrets added
Dependencies: tauri-plugin-single-instance 2.5.5 (official Tauri plugin, MIT/Apache-2.0, no network surface)
Injection:    no new input path
Auth:         no server change
DoS:          prevents duplicate server/temp run
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — a second copy now exits instead of opening a second window.
- Rollback: revert the squash commit and the lockfile entry.
