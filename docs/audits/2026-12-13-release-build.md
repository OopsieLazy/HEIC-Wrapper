# Audit addendum — release build (2026-12-13)

Scope: the first shippable Windows build after Phase 3. The changes are idle auto-stop,
temp-folder cleanup, a new icon, and the Tauri release bundle. No HTTP route changed.

Verdict: **ship after the real-phone test (A2); no new blocking finding in this diff.**

## Findings

### R1 — Idle stop can race a restart (reviewed, not a bug)

The watchdog captures its run id and calls `stop_if_current`. A server that was stopped and
started again has a different id, so the old watchdog exits without touching the new
listener. The lock is held only while taking the server, never while sleeping.

Residual: the first idle check is 30 seconds after start, so the shortest possible lifetime
is ten minutes, not less. Accepted.

### R2 — Cleanup on Stop is deliberately not done (reviewed)

`lan_stop` keeps the run folder. The desktop list still references those files and the user
may press **Convert** after closing the phone sheet. Deleting on Stop would turn a normal
action into a data-loss bug. Cleanup is tied to app exit; a crash is covered by the 24-hour
sweep. Verified: the current folder disappeared after the window closed.

### R3 — Stale sweep could delete a second instance's folder (low, accepted)

`clean_stale` deletes folders older than 24 hours. Two instances started a day apart could
overlap, but the app is single-window and normally single-instance in use. The age guard is
the compromise that lets a crash be cleaned without risking a fresh run.

### R4 — Unsigned installer (medium, open)

The NSIS and MSI artifacts are unsigned. Windows SmartScreen will warn on first launch until
the owner buys a code-signing certificate. This is a distribution trust issue, not a code
vulnerability. Recorded for Phase 5; do not describe the build as “signed”.

### R5 — Firewall still has no in-app hint (medium, open — A4)

Observed on 2026-12-13: dismissed first-run prompts had left **Block** rules named
`Drop Station` for `heic-drop-app.exe` on TCP and UDP/Private. The PC could reach
`http://nottco.local/`; the phone could not connect at all. A block rule wins over an allow
rule. Deleting the blocks and adding program-scoped allows fixed the phone path. The app
still does not explain this before the first bind.

### R6 — Real phone upload is still unverified (blocking for Phase 3, A2)

No iPhone or Android hardware test has been run. Safari may transcode HEIC to JPEG, which
the `ftyp` check rejects. This remains the one blocking item before calling the phone
feature complete.

### R7 — Run id is not a secret (info)

The 32-hex folder name still exists, but it is only a folder name. Nothing authenticates
with it and it is never shown. Unchanged from PR5.

### R8 — Batch folders used UTC on Windows (fixed)

The first release run created `2026-12-14_0054` while the clock read 19:54 EST. `jiff` was
built with `tz-system` but without a zone database, so `ZonedDateTime::now()` fell back to
UTC without an error. Fix: enable `tzdb-bundle-platform` in `core/Cargo.toml`. It adds
`jiff-tzdb-platform`, which is time-zone data, not executable code. This affects folder
names only; file contents and EXIF timestamps were never in UTC.

### R9 — Rebuilt exe kept the previous icon (fixed)

After regenerating the icon, a release build produced an exe whose embedded Windows icon
still showed the previous orange tile. `tauri-build` embeds `icons/icon.ico` through a build
script, and the script did not watch that file, so Cargo reused the compiled resource.
`build.rs` now prints `cargo:rerun-if-changed=icons/icon.ico` before `tauri_build::build()`.
Verified by extracting the icon resource from the rebuilt exe.

## Evidence

- `cargo fmt --check`: clean.
- `cargo clippy --all-targets -- -D warnings`: clean.
- Idle test with a temporary 60-second limit: `stopped after 1 idle minutes`; `curl` to
  `nottco.local` exited 6; the page received `phone-stopped` and cleared the button.
- Clean exit: the current run folder was removed; an older folder remained for the sweep.
- Icon inspected at 32, 128 and 512 px.
- Release exe launched; `Phone` served port 80; `IMG_3136.HEIC` uploaded and converted to
  a 6.06 MB JPEG at 20:05 local time into `2026-12-13_2005`.
- Release run caught the UTC batch name (R8); fixed and rebuilt. The rebuilt exe's icon
  resource is the faceted green half-diamond with origami crease detail (R9).
- `npm run tauri build`: Windows release bundle produced — exe 14,433,280 bytes, MSI
  4,919,296 bytes, NSIS setup 3,298,872 bytes (see PR6 record for paths).
- `cargo audit`: no vulnerabilities; one allowed `chrono` unmaintained warning via
  `tauri-utils` → `serde_with`.

```
Security audit - 2026-12-13 (release build)
Secrets:      none; run id names a folder only
Dependencies: jiff-tzdb-platform is IANA data; one allowed chrono warning
Injection:    no shell; fixed routes; textContent; sanitised paths
Auth:         no token by design (ADR-0011); upload-only and capped
DoS:          idle stop after 10 min; caps unchanged
Privacy:      staging copies removed on exit; crash leftovers after 24 h
Blocking:     A2 real-phone test; R4 signing is a Phase 5 decision
```

## Verification update — 2026-12-14

- Merged the current-stable Rust compatibility fix from PR #1: standard-library mtime
  handling and fixed-size RGBA chunking. The fix is tested and its CI audit is in
  [2026-12-14-stable-rust.md](2026-12-14-stable-rust.md).
- Rebuilt the final Windows exe/MSI/NSIS bundles and extracted the exe icon to verify the
  origami half-diamond is embedded.
- Uploaded `IMG_3136.HEIC` with the final exe at 05:40 local time. It returned `1 saved`,
  converted to a 6,060,607-byte JPEG in `2026-12-14_0540`, and the app removed its temp
  run folder on close. The test output and temp copy were deleted.
- Final artifacts: exe 14,430,720 bytes; MSI 4,923,392 bytes; NSIS setup 3,294,476 bytes.
- CI status: Rust Windows and Ubuntu pass; security is blocked by the repository's disabled
  Dependency Graph, and the guardrail check awaits the owner's label on PR #1.
