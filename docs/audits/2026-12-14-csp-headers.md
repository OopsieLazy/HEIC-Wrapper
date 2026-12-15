# 2026-12-14 — CSP and phone security headers

**Branch:** `fix/0012-csp-headers`
**Addresses:** audit H2 (`docs/audits/2026-12-14-full-build.md`).

## What changed

| File | Change |
| --- | --- |
| `app/src-tauri/tauri.conf.json` | `security.csp` is set instead of `null` |
| `app/src-tauri/src/lan.rs` | `security_headers` middleware adds CSP, `nosniff`, `no-referrer`, `no-store` to every phone-server response |
| `docs/02-roadmap.md`, `docs/06-security.md`, `docs/08-design.md` | Record the headers and drop the old "no CSP" open item |

Desktop policy:

```
default-src 'self'; connect-src ipc: http://ipc.localhost; img-src 'self' data:;
style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'self';
frame-ancestors 'none'; form-action 'none'
```

Phone policy:

```
default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline';
connect-src 'self'; img-src 'self' data:; base-uri 'none';
form-action 'self'; frame-ancestors 'none'
```

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  pass in `app/src-tauri`.
- Release build succeeded; the exe was launched and captured: the page renders, the
  **Phone** button click works (proves Tauri IPC is not blocked by the desktop CSP).
- `curl -D - http://127.0.0.1/` returned `200` with the policy and all three extra
  headers; `POST /upload` with a real HEIC returned `1 saved` (`200`).
- Listener bound to `0.0.0.0:80` only while the app was running.

## Findings

1. **Dev mode not tested under CSP.** Vite dev uses a websocket and inline HMR script;
   `npm run tauri dev` may need `devCsp` or a dev-only relaxation if HMR is blocked.
   Release build is what ships and was tested.
2. **`style-src 'unsafe-inline'`** is required because the policy is static and Tauri may
   inject style for the window; scripts stay `'self'` on desktop and inline only on the
   self-contained phone page.
3. `img-src data:` is needed because Vite inlines the small prompt mark SVG as a `data:`
   URI in the built HTML.

## Not done

- No nonce-based phone CSP; moving the inline script to a route would allow
  `script-src 'self'`, which is a later cleanup.
- No CSP on the Vite dev server.
