# feat: add a Windows Firewall hint to the phone sheet

**Branch:** `feat/0017-firewall-hint` -> `main`
**Merge method:** squash (message: [0017-firewall-hint.merge.txt](0017-firewall-hint.merge.txt))
**Review round:** 1

## Summary

- On Windows, the phone sheet hint now says: "If the phone cannot connect, allow Drop
  Station in Windows Firewall."
- Other platforms keep the existing hint.

## Why

Addresses audit finding M4 from `docs/audits/2026-12-14-full-build.md`.

## Testing

- [x] `npm run build` passes.
- [x] Release build launched; Phone sheet captured: hint and buttons fit the window.
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (firewall hint)
Secrets:      no secrets added
Dependencies: none added
Injection:    hint text is a static string set with textContent
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — one hint string; no firewall rule is changed. Rollback: revert.
