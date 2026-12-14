# feat: give the phone a friendly LAN name (#5)

**Branch:** `feat/0005-friendly-phone-url` -> `feat/0004-lan-upload`
**Merge method:** squash (message: [0005-friendly-phone-url.merge.txt](0005-friendly-phone-url.merge.txt))
**Stacked on:** [0004](0004-lan-upload.md); merge that first
**Review round:** 1

## Summary

- Replace the IP:port + 128-bit-token URL with **`http://nottco.local/`**, advertised
  over mDNS (`mdns-sd`, `_http._tcp.local.`, instance `Drop Station`).
- Prefer **port 80** so the URL has no port; fall back to 8080, then an OS-chosen port.
  The sheet always shows the URL that actually works.
- **Remove the token.** The owner accepts uploads from any device on the Wi-Fi and asked
  for an address that is easy to remember. The protection is that the server is
  **upload-only**, not that the URL is secret (ADR-0011).
- Add compensating controls: HEIC/HEIF name + `ftyp` brand check, 64 MB per file,
  96 MB per request, 20 files per request, **200 files / 2 GB per server run**.
- Show the IP URL as a fallback under the name when they differ, because some Android
  versions and browsers do not resolve `.local`.
- Withdraw the mDNS record on `Stop`, together with closing the listener.
- Keep the core checks green on current stable Rust: use standard-library file timestamps
  and the current Clippy-recommended fixed-size RGBA chunking.
- Update the security model, architecture, implementation, design, testing, READMEs,
  code notes, changelog, and add ADR-0011 plus a Phase 3 audit addendum.

Not in this PR: idle auto-stop (A1), real-phone testing (A2), temp-folder cleanup (A3),
and tunnel PIN (Phase 4). CI still does not build `app/`; the checks below were run
locally.

Closes: n/a (Phase 3 refinement)

## Type of change

- [x] feat: new capability
- [x] docs
- [x] security model change
- [ ] fix
- [ ] Breaking change (nothing released yet)

## How it works (short)

1. The user clicks **Phone**. `lan_start` tries port 80, then 8080, then 0, binds
   `0.0.0.0`, and finds the LAN IPv4 address with a UDP socket trick.
2. It advertises `nottco.local` with `mdns-sd`. If any part of that fails, it returns the
   IP URL instead; the server still starts.
3. The sheet shows `http://nottco.local/`, the QR, and the IP fallback under it.
4. The phone opens `/`, picks photos, and posts each file to `/upload` with `FormData`.
5. `upload` checks the name, the bytes, the per-file/request caps and the per-run cap,
   then writes through `.part` + rename into `%TEMP%\dropstation-uploads\<run>\`.
6. Rust emits `phone-upload`; the page adds the paths to the list and the optional
   debounce runs one conversion.
7. **Stop** sends on the oneshot channel and calls `daemon.shutdown()`, so the port and
   the name both stop.

## Decisions and review loop

- **No token.** The owner's threat model is "anyone on my Wi-Fi may upload, as long as
  they cannot touch the computer." An upload-only server with run caps satisfies that;
  a token only added typing. Recorded as ADR-0011, which amends ADR-0007 in part.
- **`.local`, not `nottco`.** A bare `nottco` resolves to the public website. `.local` is
  the reserved multicast name space, so there is no collision.
- **Port preference 80 → 8080 → 0.** Port 80 gives the shortest URL; the fallbacks make
  the feature work when 80 is taken (common on Linux, where non-root cannot bind it).
- **IP fallback stays.** mDNS is not universal: Android before 12, some routers, and a
  blocked UDP 5353 all break `.local`. The fallback is one line in the sheet.
- **mDNS is unauthenticated.** A hostile LAN device could answer for the name. Accepted
  for a home tool and recorded as finding B2, not hidden.
- Audit: [2026-12-12-phase-3-friendly-url.md](../audits/2026-12-12-phase-3-friendly-url.md).
  B1 (open uploads) is accepted with caps; B2 (mDNS spoofing) is accepted; B5 (firewall)
  and A1/A3 stay open.
- Current-stable CI follow-up: [2026-12-14-stable-rust.md](../audits/2026-12-14-stable-rust.md).

## Testing

- [x] `cd app && npm run build`: clean, 12 modules, 33.83 kB JS / 6.87 kB CSS, 3.19 kB HTML
- [x] `cd app/src-tauri && cargo fmt --check`: clean
- [x] `cd app/src-tauri && cargo clippy --all-targets -- -D warnings`: clean
- [x] `cd app/src-tauri && cargo check`: clean
- [x] CI compatibility follow-up: `core` has 17 passing tests, and current local
      `cargo clippy --all-targets -- -D warnings` passes after replacing deprecated APIs.
- [x] App tests and Clippy: clean.
- [x] GitHub Actions on hosted stable: Rust Windows and Ubuntu pass; PR-title passes.
- [ ] Security job: blocked because repository Dependency Graph is disabled.
- [ ] Guardrail job: owner must review the guarded files and add `guardrails-reviewed`.
- [x] Sheet: `http://nottco.local/` (port 80 free), QR renders, Copy works, IP fallback
      `http://192.168.2.56/` shown
- [x] `Resolve-DnsName nottco.local` -> `A 192.168.2.56`
- [x] `GET` over the name and over the IP: both `200`, same page
- [x] Real upload `IMG_3139.HEIC` -> `1 saved` -> auto-convert -> 3.9 MB JPEG
- [x] `GET /upload` -> `405`; `GET /secret` and `GET /C:/Windows/win.ini` -> `404`
- [x] Stop: name no longer resolves (`curl` exit 6); IP refuses (`curl` exit 7)
- [x] Restart: name resolves and page answers `200` without restarting the app
- [ ] Port 8080 and ephemeral fallbacks: code paths, not observed on this host
- [ ] Real iPhone / Android upload: **open (A2)**
- [ ] Idle auto-stop: **open (A1)**
- [ ] Linux listener and firewall behaviour: pending

## Security audit

```
Security audit - 2026-12-12 (Phase 3 friendly URL)
Secrets:      no token or key remains; manual scan clean; gitleaks unavailable locally
Dependencies: mdns-sd 0.22.1 (Apache-2.0 OR MIT, default features off); cargo audit: no
              vulnerabilities, one allowed chrono unmaintained warning via tauri-utils
Injection:    no shell; fixed routes; page uses textContent; paths sanitised
Auth:         no token by design (ADR-0011); upload-only, 200 files / 2 GB per run
DoS:          64 MB/file, 96 MB/request, 20 files/request; decoder limits unchanged
Privacy:      no telemetry; logs print the port only; mDNS name is public on the LAN
Threat model: docs/06-security.md updated; T1/T2/T7 reflect the open-upload model
Blocking findings: A2 (real-phone test) unchanged; B2 accepted by the owner's threat model
```

Guardrail files touched: `CHANGELOG.md`, `SECURITY.md`, `CLAUDE.md`,
`.github/pull_request_template.md`. The owner must add the `guardrails-reviewed` label.

## Owner questions

| # | Question | Recommendation |
| --- | --- | --- |
| Q1 | Is the open upload model right, knowing anyone on the Wi-Fi can post files? | Yes, given the stated threat model; the server cannot read the PC, and the caps bound abuse |
| Q2 | Should the name be `nottco.local` or something like `drop.nottco.local`? | Keep `nottco.local`; it is shortest, and `.local` cannot collide with the public site |
| Q3 | Should the IP fallback stay visible on the sheet? | Yes; it is the only route on older Android and on networks that block multicast |

## Risk and rollback

- Risk: **medium**. The listener is now reachable without a secret. The mitigating
  control is architectural: no read/list/download/shell route, plus per-file, per-request
  and per-run caps. A forgotten listener is still possible (A1).
- Data or output impact: same as PR4; new folders under `Desktop\HEIC Converted\`, temp
  copies under `%TEMP%\dropstation-uploads\`; no schema or migration.
- Rollback: revert the squash commit; the token design from PR4 returns if that PR is
  still on the branch.

## Files

- `app/src-tauri/src/lan.rs`, `app/src-tauri/src/phone.html`
- `app/src-tauri/Cargo.toml`, `app/src-tauri/Cargo.lock`
- `core/Cargo.toml`, `core/Cargo.lock`, `core/src/meta.rs`, `core/src/encode.rs`
- `app/src/main.js`, `app/README.md`
- `docs/adr/0011-friendly-lan-name.md`, `docs/adr/README.md`,
  `docs/adr/0003-phone-transfer.md`, `docs/adr/0007-security-model.md`
- `docs/audits/2026-12-12-phase-3-friendly-url.md`, `docs/audits/README.md`
- `docs/audits/2026-12-14-stable-rust.md`
- `docs/code/app-lan.md`, `docs/code/app-phone-page.md`, `docs/code/README.md`
- `docs/code/core-meta.md`, `docs/code/core-encode.md`
- `docs/pr/0005-friendly-phone-url.md`, `docs/pr/0005-friendly-phone-url.merge.txt`,
  `docs/pr/README.md`
- `CHANGELOG.md`, `SECURITY.md`, `CLAUDE.md`, `.github/pull_request_template.md`
- `docs/README.md`, `docs/01-architecture.md`, `docs/02-roadmap.md`,
  `docs/03-implementation.md`, `docs/04-how-it-works.md`, `docs/05-testing.md`,
  `docs/06-security.md`, `docs/07-glossary.md`, `docs/08-design.md`
