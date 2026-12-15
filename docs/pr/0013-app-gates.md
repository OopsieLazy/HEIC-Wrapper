# ci: check the app crate and frontend in CI

**Branch:** `ci/0013-app-gates` -> `main`
**Merge method:** squash (message: [0013-app-gates.merge.txt](0013-app-gates.merge.txt))
**Review round:** 1

## Summary

- Add a Windows `app` CI job: `cargo fmt --check`, clippy, tests in `app/src-tauri`.
- Add a `frontend` CI job: `npm ci`, `npm run build`, `npm audit --omit=dev`.
- Run `cargo audit` against the app crate as well as core.

## Why

CI only checked `core/`, so the desktop crate and the Vite page could break or pick up a
vulnerable dependency without any gate. Addresses audit finding H3.

## Testing

- [x] Local equivalents pass (app fmt/clippy/test, cargo audit, npm ci/build/audit).
- [ ] CI on this PR: pending; guardrails job expects `guardrails-reviewed` label
      (workflow file changed).

## Security audit

```
Security audit - 2026-12-14 (CI app gates)
Secrets:      no secrets; standard GITHUB_TOKEN permissions
Dependencies: new CI action actions/setup-node pinned to v4.4.0 SHA; cargo audit now covers app
Injection:    no runtime code changed
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: owner label guardrails-reviewed required for workflow change
```

Guardrail files touched: `.github/workflows/ci.yml` — needs `guardrails-reviewed`.

## Risk and rollback

- Risk: **low** — CI only; if a new job is misconfigured, revert the squash commit.
