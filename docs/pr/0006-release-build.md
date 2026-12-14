# feat: stop idle receivers and ship a release build (#6)

**Branch:** `feat/0006-release-build` -> `feat/0005-friendly-phone-url`
**Merge method:** squash (message: [0006-release-build.merge.txt](0006-release-build.merge.txt))
**Stacked on:** [0005](0005-friendly-phone-url.md); merge that first
**Review round:** 1

## Summary

- **Idle auto-stop (A1).** The phone server stops itself after ten minutes without a
  request, closes the listener, withdraws `nottco.local`, and emits `phone-stopped` so the
  window turns the **Phone** button off.
- **Temp cleanup (A3).** A clean app exit deletes the last run's
  `%TEMP%\dropstation-uploads\<run>\`; folders left by a crash are swept on a later start
  once they are older than 24 hours.
- **New icon.** The lower half of the green diamond: a rounded downward triangle folded
  into origami facets with crease lines, no lettering and no separate arrow. Authored as
  `app/src-tauri/app-icon.svg` and generated into every Tauri size (ICO, ICNS, PNG and
  Windows Store sets).
- Build the first Windows release bundle (NSIS installer and MSI) and document the
  artifact paths.
- Fix batch-folder timestamps on Windows: `jiff` had `tz-system` but no zone database, so
  `ZonedDateTime::now()` silently used UTC. Add `tzdb-bundle-platform`.
- Update the security model, ADR-0011, roadmap, testing, design, READMEs, code notes and
  changelog.

Not in this PR: real-phone testing (A2), an in-app firewall hint (A4), native drag-out
(ADR-0009), the tunnel PIN (Phase 4), and Linux packaging. CI still does not build `app/`;
the checks below were run locally.

Closes: A1, A3 (Phase 3 audit)

## Type of change

- [x] feat: new capability
- [x] fix: closes two open security findings
- [x] docs
- [x] build / packaging
- [ ] Breaking change (nothing released yet)

## How it works (short)

1. `UploadCtx` records `started` and an atomic `last_seen`. `phone_page` and `upload` call
   `touch()`, so a page load, a request start and every saved file reset the clock.
2. A watchdog sleeps 30 seconds, checks whether the last request was at least ten minutes
   ago, and calls `stop_if_current(run)`. The run id check means an old watchdog cannot
   stop a newer server after a quick Stop/Start.
3. On an idle stop, Rust emits `phone-stopped`; the page clears the sheet, turns the button
   off and shows a toast.
4. On `RunEvent::Exit`, `cleanup_on_exit` removes the last run folder. `clean_stale` removes
   folders older than 24 hours at the next start, which covers crashes and force-kills.
5. `npx tauri icon src-tauri/app-icon.svg` regenerates the platform icons; the release
   build bundles them.
6. The first release run produced `2026-12-14_0054` at 19:54 EST. Jiff needs
   `tzdb-bundle-platform` to map the Windows zone; without it `now()` falls back to UTC.
   The feature is now on and the folder name is local time.
7. `build.rs` now watches `icons/icon.ico` (`rerun-if-changed`), so regenerating the icon
   always re-embeds it; before, Cargo reused the old Windows resource.

## Decisions and review loop

- **Ten minutes, not two.** Ten minutes covers picking and sending a batch without leaving
  a forgotten listener open for an afternoon. The check interval is 30 seconds, so the
  worst-case window is 10 min 30 s.
- **No cleanup on Stop.** The desktop list still points at the uploaded files and the user
  may press Convert after closing the sheet. Deleting on Stop would break that flow.
  Cleanup happens on exit or after a day, not on a routine Stop.
- **Fresh folders are protected.** The stale sweep only deletes folders older than 24
  hours, so a second instance cannot delete the first one's staging copies.
- **Icon direction.** The owner asked for a Git-like mark, then simplified it: keep the
  green diamond but show only its lower half, a rounded downward triangle, then give it an
  origami texture. The shape is split into four folded planes with crease lines and
  light-from-upper-left shading; the shape itself is the download mark — no H, no separate
  arrow. The authoring source is SVG so each iteration regenerates every platform size.
- Audit: [2026-12-13-release-build.md](../audits/2026-12-13-release-build.md). R4 (unsigned
  installer) and R5/A4 (firewall hint) are open; A2 remains the blocking hardware test.

## Testing

- [x] `cd app && npm run build`: clean, 12 modules, 34.09 kB JS / 6.87 kB CSS / 3.19 kB HTML
- [x] `cd app/src-tauri && cargo fmt --check`: clean
- [x] `cd app/src-tauri && cargo clippy --all-targets -- -D warnings`: clean
- [x] `cargo test --manifest-path core/Cargo.toml`: 17 passed; app test target passed
      (0 app-specific tests yet).
- [x] Clippy for core and app passes with `-D warnings` on local Rust 1.96.
- [x] `npm audit --omit=dev`: zero vulnerabilities.
- [x] `cargo audit --file core/Cargo.lock`: clean; app lockfile has one documented
      unmaintained-`chrono` warning through Tauri.
- [x] Idle stop with a temporary 60-second limit: log line after ~65 s, `nottco.local`
      stopped resolving (`curl` exit 6), button turned off. Limit restored to ten minutes
      before the release build.
- [x] Clean exit: the current run folder disappeared after the window closed; an older
      folder stayed for the 24-hour sweep.
- [x] Icon at 32, 128 and 512 px: the origami half-diamond facets stay legible.
- [x] Release exe launches, **Phone** starts on port 80, and a real `IMG_3136.HEIC`
      uploads (`1 saved`) and converts to a 6.06 MB JPEG in `2026-12-14_0540` (local time).
- [x] The icon resource extracted from the rebuilt exe is the green origami half-diamond.
- [x] Closing the app removed the run folder under `%TEMP%\dropstation-uploads\`.
- [x] Final artifacts: `heic-drop-app.exe` 14,430,720 bytes; MSI 4,923,392 bytes; NSIS
      setup 3,294,476 bytes.
- [x] GitHub Actions on PR #2: Rust Windows and Ubuntu, PR title, and guardrails checks
      pass. Security is blocked only by GitHub's disabled Dependency Graph setting.
- [ ] Real iPhone / Android upload: **still open (A2)**
- [ ] Windows installer run on a clean profile: not run here
- [ ] Linux build: pending

## Security audit

```
Security audit - 2026-12-13 (release build)
Secrets:      no token or key; the run id only names a temp folder
Dependencies: no new code crates; jiff-tzdb-platform is IANA data; cargo audit: no
              vulnerabilities, one allowed chrono warning
Injection:    no shell; fixed routes; page uses textContent; paths sanitised
Auth:         no token by design (ADR-0011); upload-only, 200 files / 2 GB per run
DoS:          idle stop after 10 min; 64 MB/file, 96 MB/request, 20 files/request
Privacy:      temp copies removed on exit; crash leftovers swept after 24 h
Threat model: docs/06-security.md updated; A1 and A3 closed
Blocking findings: A2 (real-phone test) remains open
```

Guardrail files touched (per the PR template): **none**. `CHANGELOG.md` is updated but is
not one of the files gated by the guardrail workflow, so no `guardrails-reviewed` label is
required.

## Risk and rollback

- Risk: **low**. The new code only shortens the listener's lifetime and deletes its own
  staging folder. It adds no route and no privilege.
- Data impact: an upload is convertible until the app exits; after exit the staging copy is
  gone, while the converted output stays in the chosen folder.
- Rollback: revert the squash commit; PR5 behaviour (manual Stop only, no cleanup) returns.

## Files

- `app/src-tauri/src/lan.rs`, `app/src-tauri/src/lib.rs`, `app/src/main.js`
- `app/src-tauri/Cargo.toml` (`tokio` `time` feature), `app/src-tauri/build.rs`
- `core/Cargo.toml` (`jiff` `tzdb-bundle-platform`)
- `app/src-tauri/app-icon.svg` and `app/src-tauri/icons/*`
- `docs/adr/0011-friendly-lan-name.md`, `docs/02-roadmap.md`, `docs/04-how-it-works.md`,
  `docs/05-testing.md`, `docs/06-security.md`, `docs/08-design.md`, `docs/code/app-lan.md`
- `README.md`, `app/README.md`, `CHANGELOG.md`
- `docs/pr/0006-release-build.md`, `docs/pr/0006-release-build.merge.txt`,
  `docs/pr/README.md`
