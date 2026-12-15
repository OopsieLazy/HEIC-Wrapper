# docs: full build audit and real-phone test record

**Branch:** `docs/0011-full-audit` -> `main`
**Merge method:** squash (message: [0011-full-audit.merge.txt](0011-full-audit.merge.txt))
**Review round:** 1

## Summary

- Add the 2026-12-14 full build audit with checks, findings, severities and next passes.
- Record the owner-confirmed real-phone upload test (A2) in testing and roadmap docs.

## Why

`CLAUDE.md` §3.7 requires a senior-engineer audit after every pass, and the owner asked
for a full audit of the current build before continuing with gaps and remaining phases.
The real-phone test was the largest open risk; it now passes.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| Audit misses a security issue | Findings list in `docs/audits/2026-12-14-full-build.md` | A gap ships unaddressed | Follow-up PRs one per finding |
| Phone evidence overstated | Testing doc wording says owner-confirmed, device not recorded | Future reader assumes both platforms tested | Wording keeps the gap explicit |

## Testing

- [x] All audit checks run locally; results recorded in the audit.
- [x] `cargo fmt`, clippy, tests, audit for core and app; npm audit and build.
- [x] Release exe launched and prompt mark captured.
- [x] Owner confirmed real-phone upload works.

## Security audit — 2026-12-14 (full build audit)

```
Security audit - 2026-12-14 (full build audit)
Secrets:      gitleaks unavailable locally; hosted security check green on PR #6/#7
Dependencies: core cargo audit clean; app has allowed chrono unmaintained warning; npm 0 vulnerabilities
Injection:    no new code; findings recorded (raw_arg path validation)
Auth:         upload-only LAN model unchanged
DoS:          body/file/run caps exist; concurrency cap finding recorded
Privacy:      no telemetry; temp cleanup unchanged
Threat model: docs/06-security.md unchanged by this docs-only PR
Blocking findings: H1 drag-out, H2 CSP, H3 CI app gates, H4 app tests, H5 signing/release
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — documentation only.
- Rollback: revert the squash commit.
