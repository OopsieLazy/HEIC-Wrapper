# 2026-12-14 — full build audit

**Scope:** the current build on `main` plus open PR #6 (taskbar icon scale) and PR #7
(prompt mark). Release tree in `release/`: exe, MSI, NSIS setup.
**Hat:** senior engineer / security review, as required by `CLAUDE.md` §3.7 and §9.

## 1. Checks that ran

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` (`core`) | pass |
| `cargo clippy --all-targets -- -D warnings` (`core`) | pass |
| `cargo test` (`core`) | pass; 17 tests + 1 ignored real-corpus test |
| `cargo audit` (`core`, 83 crates) | clean |
| `cargo fmt --all -- --check` (`app/src-tauri`) | pass |
| `cargo clippy --all-targets -- -D warnings` (`app/src-tauri`) | pass |
| `cargo test` (`app/src-tauri`) | pass, **0 tests** |
| `cargo audit` (`app/src-tauri`, 499 crates) | 1 warning: `chrono 0.4.46` unmaintained (`RUSTSEC-2026-0543`), allowed |
| `npm audit --omit=dev` and `npm audit` | 0 vulnerabilities |
| `npm run build` (Vite) | pass; mark SVG inlined as `data:` |
| `gitleaks` locally | not installed; hosted `security` check passed on PRs #6/#7 |
| Release build (`tauri build`, both open changes) | exe 13.76 MB, MSI 4.70 MB, NSIS 3.14 MB |
| Release exe launched + window captured | pass; triangle mark above "Drop HEIC", no amber square |
| Real phone upload | owner confirmed it works (2026-12-14) |

Release hashes for the audited build:

| File | SHA256 |
| --- | --- |
| `Drop Station.exe` | `5B4ACCEC9E1F17488BC2A173A46CE381825BE0D676B3123ED9EFCA1DF11D9917` |
| `Drop Station_0.1.0_x64_en-US.msi` | `677FB55E2D4F64ECC11B65F5F6935320CCA59A61A3F229FC63495FD788F5266B` |
| `Drop Station_0.1.0_x64-setup.exe` | `5A44A1E25530FBB8696FBD89FE7B32006C0D946EB52780142464792423EB230F` |

## 2. Findings

### High — fix before calling the tool complete

| # | Finding | Where | Why it matters | Action |
| --- | --- | --- | --- | --- |
| H1 | Drag-out of result rows is not implemented | `app/src/main.js`, `app/src-tauri/src/lib.rs` | Required by `CLAUDE.md` §10 and ADR-0009; users must use `S`/`C`/`Open` instead | Implement in its own PR; keep fallbacks |
| H2 | CSP is `null` on the desktop page; phone page sends no CSP or security headers | `app/src-tauri/tauri.conf.json`, `app/src-tauri/src/lan.rs` | §9 and roadmap Phase 3 require it; defence in depth against XSS in a WebView and against framing/injection on the LAN page | Set strict CSP for desktop + headers middleware on the phone server |
| H3 | CI does not check the app crate or frontend | `.github/workflows/ci.yml` | `app/src-tauri` clippy/fmt/test and `npm build`/`npm audit` never run in CI; a broken app or new vulnerable npm package would merge | Add app gates + npm audit; add LAN unit tests |
| H4 | No app-level tests (`lan.rs` 0 tests) | `app/src-tauri/src` | Upload caps, filename checks, mime check, idle logic are untested code | Add pure-function tests and handler tests |
| H5 | Unsigned installers and no tagged Release | `release/`, repo state | Every other PC shows SmartScreen; no download page with checksums | Sign (certificate) or state unsigned; tag `v0.1.0` and attach artifacts + SHA256 |

### Medium

| # | Finding | Where | Detail / fix |
| --- | --- | --- | --- |
| M1 | Upload session caps can be overshot by concurrent requests | `lan.rs` `upload()` | `files`/`bytes` are read, then incremented after the async write. Two simultaneous requests can both pass the check. Use `fetch_update` reservation before writing, or serialize uploads with a semaphore |
| M2 | Up to 96 MB is buffered per request with no concurrency limit | `lan.rs` | `DefaultBodyLimit` caps one request, but N parallel requests each buffer their body. Add a small upload semaphore (for example 1–2 permits) and return `429` when busy |
| M3 | `reveal` / `open_folder` pass a frontend string into `raw_arg(format!(...))` | `lib.rs` lines 171–220 | A compromised WebView could pass quotes/flags. Validate the path exists and contains no control/quote characters, or avoid `raw_arg` |
| M4 | No firewall hint | `lan.rs`, `main.js` | A dismissed Windows Firewall prompt can leave a Block rule; user sees only a non-resolving URL. Detect or document it |
| M5 | No single-instance guard | `lib.rs` | Two copies can fight over port 80/8080 and temp folders. Add `tauri-plugin-single-instance` or a named mutex |
| M6 | `place_on_monitor` comment/code disagree | `lib.rs` line 485 | Comment says out-of-range falls back to first display; code clamps to the last. Fix comment or behaviour |
| M7 | Phone page rejects non-HEIC payloads (Safari may transcode) | `lan.rs` `is_heic_name` / `looks_like_heic` | Phone test passed, but keep the limitation documented; decide later whether to accept JPEG |
| M8 | Linux never built or tested | CI, docs | Phase 5 requires AppImage/.deb and a launch check; rounded corners/menu unverified |
| M9 | Installer install/uninstall/upgrade never tested on a clean machine | `release/` | Needed before a public release |
| M10 | Optional tunnel Phase 4 not started | `CLAUDE.md` §2, roadmap | Optional; either implement or mark deferred in roadmap |

### Low

| # | Finding | Where |
| --- | --- | --- |
| L1 | No Dependabot/Renovate config | `.github/` |
| L2 | No `THIRD_PARTY_NOTICES.md` / licence scan (`cargo-deny`) | repo root |
| L3 | `app/src-tauri/Cargo.toml` description still says "HEIC Drop desktop shell" | Cargo.toml line 4 |
| L4 | No version/About display in the app | UI |
| L5 | High-DPI 125%/150% not checked | UI |
| L6 | `chrono` unmaintained warning accepted | `app/src-tauri` transitive |
| L7 | Starting a new run overwrites `run_dir`, so a stopped run's temp folder is only swept after 24 h | `lan.rs` |
| L8 | `lan_start` can leak the bound listener/mDNS registration if `qr_svg` or `create_dir_all` fails after bind | `lan.rs` lines 190–199 |

## 3. What is already solid

- Core conversion is clean: fmt, clippy, 17 tests, `cargo audit` clean, real-corpus
  evidence recorded.
- Security model of the phone server matches its threat model: upload-only, no file read
  route, extension + `ftyp` brand check, caps, sanitised names, `.part` rename.
- No secrets in the working tree; `.gitignore` covers `HEIC/`, `converted/`, `.env*`,
  keys, logs; `release/` is locally excluded and untracked.
- No `eval`, no shell strings built from user input except the `raw_arg` finding above.
- Rows and errors use `textContent`; the only `innerHTML` assignments are clearing lists
  and inserting the server-generated QR SVG.
- Checking in `main.js`: phone auto-stop, cleanup and temp sweeps match the documented
  behaviour.

## 4. Next passes (in order)

1. **CSP + phone security headers** (`fix/0012-csp-headers`).
2. **CI app gates + npm audit** (`ci/0013-app-gates`, needs `guardrails-reviewed` label).
3. **LAN upload tests + cap/semaphore hardening** (`fix/0014-lan-hardening`).
4. **Firewall hint** (`feat/0015-firewall-hint`).
5. **Drag-out rows** (`feat/0016-drag-out`).
6. **Single-instance guard** and release hygiene (tag, checksums, signing decision).
7. **Linux packaging** and clean-VM installer test.

Note: PR #6 and PR #7 both edit `docs/pr/README.md`; whichever merges second will need
a one-line conflict resolution.
