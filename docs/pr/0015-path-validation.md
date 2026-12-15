# fix: validate file-manager paths and monitor fallback

**Branch:** `fix/0015-path-validation` -> `main`
**Merge method:** squash (message: [0015-path-validation.merge.txt](0015-path-validation.merge.txt))
**Review round:** 1

## Summary

- Validate API paths (non-empty, no quotes or control characters, must exist) before
  passing them to `explorer` or `xdg-open`.
- Make `monitor_index` fall back to display 1 when a saved display index is out of range.
- Add 3 unit tests.

## Why

Addresses audit findings M3 and M6 from `docs/audits/2026-12-14-full-build.md`.

## Testing

- [x] App `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
      (3 passed).
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (path validation)
Secrets:      no secrets added
Dependencies: none added
Injection:    path strings validated before explorer/xdg-open; quotes and controls rejected
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — path checks only reject invalid/missing paths; monitor fallback changes
  which screen an unplugged saved display maps to. Rollback: revert the squash commit.
