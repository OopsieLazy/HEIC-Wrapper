# fix: harden LAN upload caps and add server tests

**Branch:** `fix/0014-lan-hardening` -> `main`
**Merge method:** squash (message: [0014-lan-hardening.merge.txt](0014-lan-hardening.merge.txt))
**Review round:** 1

## Summary

- Cap concurrent upload requests at 2 with a semaphore (bounds peak buffered memory).
- Reserve session file/byte slots atomically before writing; release on write failure.
- Create the upload folder before mDNS and clean up on QR failure.
- Add 5 unit tests for upload naming, HEIF signature, session caps and run id.

## Why

Addresses audit findings H4, M1, M2 and L8 from `docs/audits/2026-12-14-full-build.md`.

## Testing

- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
      (5 passed) in `app/src-tauri`.
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (LAN hardening)
Secrets:      no secrets added
Dependencies: none added (tokio semaphore already in dependency tree)
Injection:    no new user-controlled code path
Auth:         upload-only LAN model unchanged
DoS:          upload concurrency capped at 2; session caps reserved atomically
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — caps are now stricter under concurrency; single phone uploads behave
  the same. Rollback: revert the squash commit.
