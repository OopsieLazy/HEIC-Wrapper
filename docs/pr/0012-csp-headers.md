# fix: enforce CSP and phone security headers

**Branch:** `fix/0012-csp-headers` -> `main`
**Merge method:** squash (message: [0012-csp-headers.merge.txt](0012-csp-headers.merge.txt))
**Review round:** 1

## Summary

- Set a strict Content-Security-Policy for the desktop page in `tauri.conf.json`.
- Add CSP, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` and
  `Cache-Control: no-store` on every phone-server response.

## Why

Addresses audit finding H2 from `docs/audits/2026-12-14-full-build.md`: `security.csp`
was `null` and the LAN phone page shipped without a CSP.

## Testing

- [x] App fmt, clippy and tests pass.
- [x] Release exe launched: page renders and **Phone** button works under the new CSP.
- [x] Phone page headers observed with `curl -D -`; upload of a real HEIC returned `1 saved`.
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (CSP and headers)
Secrets:      no secrets added
Dependencies: none added
Injection:    CSP added on desktop and phone; phone page also gets nosniff/no-referrer/no-store
Auth:         upload-only LAN model unchanged
DoS:          no runtime cap change
Privacy:      no telemetry
Threat model: docs/06-security.md updated to match the headers
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low-medium** — a too-strict CSP can block a page resource; tested on the release
  build (page render, IPC, QR/phone, upload). Rollback: revert the squash commit.
