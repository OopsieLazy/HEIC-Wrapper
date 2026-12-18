# chore: add Dependabot and tidy project metadata

**Branch:** `chore/0019-hygiene` -> `main`
**Merge method:** squash (message: [0019-hygiene.merge.txt](0019-hygiene.merge.txt))
**Review round:** 1

## Summary

- Add `.github/dependabot.yml` for Cargo (`core`, `app/src-tauri`), npm (`app`) and
  GitHub Actions.
- Fix crate description and CHANGELOG encoding/entries; mark merged PRs in the record
  table.

## Why

Hygiene after the PR #6–#14 merge stack; closes audit L1 and L3.

## Testing

- [x] Docs/table checked; no code changed.
- [ ] CI on this PR: pending; `guardrails-reviewed` label needed for `.github/`.

## Security audit

```
Security audit - 2026-12-14 (hygiene)
Secrets:      no secrets added
Dependencies: Dependabot config only; no new dependency
Injection:    no code change
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: owner label guardrails-reviewed for .github/dependabot.yml
```

Guardrail files touched: `.github/dependabot.yml`.

## Risk and rollback

- Risk: **low** — config/docs only. Rollback: revert the squash commit.
