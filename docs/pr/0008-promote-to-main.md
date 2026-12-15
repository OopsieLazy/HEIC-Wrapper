# feat: add Drop Station desktop app with phone upload

**Branch:** `feat/0007-release-promotion` -> `main`
**Merge method:** squash (message: [0008-promote-to-main.merge.txt](0008-promote-to-main.merge.txt))
**Stacked on:** PR #3 (`feat/0007` -> `feat/0004`) and PR #4 (donation research docs).
**Review round:** 1

## Summary

This is the release promotion to `main`. Everything since the Phase 0 scaffold:

- Phase 1: `core/` conversion library and CLI (pure-Rust HEIC decode, JPEG / WebP / PNG).
- Phase 2: Tauri 2 desktop shell, 300 x 400 widget, native menu, scrollable results list.
- Phone upload over the LAN: `nottco.local` + mDNS + QR, upload-only server, idle stop,
  temp-folder cleanup.
- Release build: origami half-diamond icon, local-time batch names, stable-Rust fixes.
- `docs/research/2026-12-donations.md` (research only, no code).

## Why

`main` is still the Phase 0 scaffold. All feature work was merged through the branch
stack (`main -> feat/0004 -> feat/0007`) and none of it has reached `main` yet. Until
this lands, a fresh checkout of `main` has an outdated `CLAUDE.md` and no app.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| `main` gets a tree without the Phase 1 core | `core/`, `app/`, `legacy/` added | Build fails on a clean clone | CI rust ubuntu + windows |
| Release build missing a late fix | Stable-Rust mtime/timestamp fixes in the diff | Batch names or mtime copy wrong on Windows | Core tests; release test run |
| Unrelated docs slip in | Research note only, no runtime change | None | Diff review |

## Testing

- [x] Windows release build produced exe, MSI and NSIS setup.
- [x] Release exe launched; phone upload returned `1 saved`, converted a HEIC, temp run
      folder deleted on exit; test batch removed.
- [x] Idle auto-stop verified with a temporary 60 s limit; constants restored.
- [x] Core tests pass (17); app tests, clippy, `cargo fmt --check` clean; `npm audit --omit=dev` 0.
- [x] CI green on PR #3 and PR #4 (security, rust ubuntu/windows, pr-title, guardrails).
- [ ] CI on this promotion PR: pending.
- [ ] Real iPhone/Android upload (A2): still open; needs a real-device retest.

## Security audit

```
Security audit - 2026-12-14 (promote to main)
Secrets:      gitleaks check passed on PR #3/#4; no secret-bearing files in diff
Dependencies: core cargo audit clean; app has the documented chrono warning
Injection:    no shell from user input; HTML escaped; upload paths sanitised
Auth:         upload-only LAN server, tokenless with caps; not bound beyond LAN
DoS:          file/request/run caps and idle stop on; decoder is pure Rust
Privacy:      temp copies deleted on clean exit; no telemetry
Threat model: docs/06-security.md current
Blocking findings: none new; A2 real-phone, unsigned installer and drag-out remain open release decisions
```

Guardrail files touched: `.github/` and `CLAUDE.md` are already on `main`; this diff
adds the app, core and docs. Owner adds `guardrails-reviewed` if the workflow asks.

## Owner questions

- none

## Risk and rollback

- Risk: **medium** - large release diff, but every commit was reviewed and CI-checked
  in PR #1 to #4.
- Data or output impact: none on existing files; output stays under
  `Desktop\HEIC Converted\<timestamp>\`.
- Rollback: revert the squash commit; the feature branches remain until deleted.

## Audit

- [2026-12-14 release promotion](../audits/2026-12-14-release-promotion.md)

## Notes

- PR #4 (`docs/0008-donation-research`) merged without its own `docs/pr/` record; its
  content is `docs/research/2026-12-donations.md`, included here.
