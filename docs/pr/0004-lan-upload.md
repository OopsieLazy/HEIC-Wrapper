# feat: add phone upload over the LAN (#4)

**Branch:** `feat/0004-lan-upload` -> `main`
**Merge method:** squash (message: [0004-lan-upload.merge.txt](0004-lan-upload.merge.txt))
**Stacked on:** [0003](0003-desktop-shell.md); merge that first
**Review round:** 1

## Summary

- Add `app/src-tauri/src/lan.rs`: an axum 0.8 server on an ephemeral port, bound to every
  IPv4 interface only while phone upload is on. A 128-bit random token sits in the URL
  path; a wrong token is a plain `404`.
- Serve one **plain HTML page** (`phone.html`) compiled into the binary with
  `include_str!`: ES5 only, no framework, no remote asset, one XHR per file, relative
  upload URL.
- Show the LAN URL and an SVG QR code in a sheet over the widget. `Copy link` copies the
  URL; `Stop` closes the listener and a restart gets a new port and a new token.
- Validate every upload: `.heic`/`.heif` name, real ISO-BMFF `ftyp` + HEIF brand, 64 MB
  per file, 96 MB per request, 20 files per request. Names go through the same
  `sanitize_stem` / `unique_target` as the desktop, and writes use `.part` + rename.
- Land uploads in `%TEMP%\dropstation-uploads\<token>\`, then feed them into the normal
  conversion path. With auto-convert on, a 500 ms debounce turns a burst of photos into
  one timestamped batch instead of one batch per photo.
- Add the Phase 3 audit at `docs/audits/2026-12-12-phase-3-lan.md` (A1–A10), and
  line-by-line notes in `docs/code/app-lan.md` and `docs/code/app-phone-page.md`.
- Update the design record, walkthrough, testing notes, security rules, READMEs and
  changelog for the phone path.

Not in this PR: idle auto-stop (A1), real-phone testing (A2), temp-folder cleanup (A3),
and drag-out (ADR-0009). CI still does not build `app/`; the checks below were run locally.

Closes: n/a (Phase 3 slice)

## Type of change

- [x] feat: new capability
- [x] docs
- [ ] fix
- [ ] Breaking change (nothing released yet)

## How it works (short)

1. The user opens the title-bar menu and picks **Phone upload**. The page calls
   `lan_start`.
2. Rust makes a 16-byte random token, binds `0.0.0.0:0`, reads the chosen port back,
   finds the LAN IPv4 address with a UDP socket trick, renders the QR, and stores the
   server handle in `LanState`.
3. The sheet shows the URL and the QR. Scanning it opens `/u/<token>/`.
4. The phone page posts each chosen file to `/u/<token>/upload` with `FormData`.
5. `upload` checks the token, then for each part: name, size, container header. Good files
   are written to the run's temp folder through `.part` then rename. Bad files are counted
   as rejected.
6. On success Rust emits `phone-upload` with absolute paths. The page adds them to the
   list; the optional debounce runs one conversion.
7. `Stop` sends on a oneshot channel; axum stops accepting and closes the port.

## Decisions and review loop

- A native server rather than a cloud relay: the phone and PC are already on the same
  Wi-Fi, and a relay would upload personal photos to a third party. Phase 4's tunnel is
  still separate and opt-in.
- A random path token, not a PIN: a QR code carries a long URL better than a human types
  a code, and 128 bits makes guessing impractical. The token is never logged.
- HEIC/HEIF only, even though the page could accept JPEG: the product exists to convert
  HEIC. Accepting JPEG would silently create a second path with different expectations.
  A2 records the iOS Safari risk that may make this too strict.
- One XHR per file, sequential: simpler state, honest progress, and no 20-socket burst
  from a phone.
- Audit: [2026-12-12-phase-3-lan.md](../audits/2026-12-12-phase-3-lan.md). A1 (no idle
  auto-stop) and A2 (real phone untested) are **open** and called out in the verdict. A3
  (temp folders), A4 (firewall prompt), A6 (start race) and A9 (loopback fallback) are
  low-severity follow-ups. A5 (CSP) is deferred to Phase 5. A8 and A10 are documented and
  accepted.

## Testing

- [x] `cd app && npm run build`: clean, 12 modules, 33.68 kB JS / 6.87 kB CSS, 3.19 kB HTML
- [x] `cd app/src-tauri && cargo fmt --check`: clean
- [x] `cd app/src-tauri && cargo clippy --all-targets -- -D warnings`: clean
- [x] `cd app/src-tauri && cargo check`: clean
- [x] Window: 300 × 210 at `1604,814`; native menu and submenus open; checks follow state
- [x] Placement: display 1 top-left `16,16`; display 3 corners `-1350,165`, `-316,165`,
      `-1350,651`, `-316,651`
- [x] Phone sheet: URL `http://192.168.2.56:61353/u/<32 hex>/`, QR renders, Copy works
- [x] Phone page in Chromium at 800 px: no console errors; “1 photo sent.”
- [x] Real upload: `IMG_3137.HEIC` -> temp file -> auto-convert -> `2026-12-12_1058`,
      2 JPEGs ~4.0 MB
- [x] Wrong token: `POST` -> `404 not found`, no file written
- [x] Renamed text file as `.HEIC`: `400 No HEIC photos were accepted (1 rejected).`
- [x] Stop: old URL `curl` exit 7 (connection refused)
- [x] Restart: new port (`60164` -> `61353`) and new token
- [ ] Real iPhone / Android upload: **open (A2)**
- [ ] Idle auto-stop: **open (A1)**
- [ ] Linux listener, firewall behaviour, high-DPI: pending

## Security audit

```
Security audit - 2026-12-12 (Phase 3)
Secrets:      gitleaks unavailable locally; manual scan of every new file clean
Dependencies: npm audit 0; cargo audit app run for this pass (see audit)
Injection:    no shell; uploads use std/tokio fs calls; page uses textContent
Auth:         128-bit random token in the path; wrong token -> 404; new token per start
DoS:          96 MB request cap, 64 MB per file, 20 files; decoder limits unchanged
Privacy:      no telemetry; server logs port only, never the token or file contents
Threat model: docs/06-security.md updated; T1/T2/T7 implemented, auto-stop still open
Blocking findings: A2 (real-phone test); A1 (idle auto-stop) must close or be accepted
```

Guardrail files touched: `CHANGELOG.md`. The owner must add the `guardrails-reviewed`
label.

## Owner questions

| # | Question | Recommendation |
| --- | --- | --- |
| Q1 | Is HEIC-only right for the phone page, given iOS may transcode to JPEG? | Test a real iPhone first (A2). If it transcodes, either accept JPEG or tell the user to switch the camera to High Efficiency |
| Q2 | Should the server auto-stop after N minutes idle? | Yes, medium finding A1; 10–15 minutes is enough for a photo session |
| Q3 | Should temp uploads be deleted on Stop? | Yes (A3); the copies are personal photos in a predictable folder |

## Risk and rollback

- Risk: **medium**. This is the first network listener. It is opt-in, token-gated,
  read-only-by-design, size-capped, and validates the container, but a forgotten server
  stays open until Stop or app exit (A1).
- Data or output impact: new folders under `Desktop\HEIC Converted\`; temp copies under
  `%TEMP%\dropstation-uploads\`; no repo data, no schema, no migration.
- Rollback: revert the squash commit. Output and temp folders are not touched by a revert.

## Files

- `app/src-tauri/src/lan.rs`, `app/src-tauri/src/phone.html`
- `app/src-tauri/src/lib.rs`, `app/src-tauri/Cargo.toml`, `app/src-tauri/Cargo.lock`
- `app/index.html`, `app/src/main.js`, `app/src/styles.css`
- `docs/audits/2026-12-12-phase-3-lan.md`, `docs/audits/README.md`
- `docs/code/app-lib.md`, `app-lan.md`, `app-phone-page.md`, `app-ui.md`,
  `docs/code/README.md`
- `docs/pr/0004-lan-upload.md`, `docs/pr/0004-lan-upload.merge.txt`, `docs/pr/README.md`
- `README.md`, `app/README.md`, `docs/README.md`, `docs/02-roadmap.md`,
  `docs/04-how-it-works.md`, `docs/05-testing.md`, `docs/06-security.md`,
  `docs/08-design.md`, `CHANGELOG.md`
