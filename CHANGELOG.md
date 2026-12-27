# Changelog

All notable changes to this project are documented here. Format:
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/). Versioning:
[SemVer](https://semver.org/). The conversion crate is `0.1.0`; the first tagged app
release is `v0.1.0`.

## [Unreleased]

### Added

- Engineering process: GitHub Flow branches, Conventional Commits, squash
  merges, PR-title lint, CI on Windows and Linux, dependency review, and a
  guardrail gate for changes to CI, `CLAUDE.md`, `SECURITY.md`, and ignore files
  (ADR-0010).
- `CONTRIBUTING.md`, `SECURITY.md`, PR and issue templates, `CODEOWNERS`, and
  `docs/pr/` records with the exact squash message for each PR.
- `docs/adr/0010-engineering-process.md`.
- Phase 2 desktop shell (`app/`): a 300 x 210 borderless rounded widget with a
  **native title-bar menu** for Format, Quality, Display, Corner, Save to and
  Settings; live rows, reveal/copy/open fallbacks, and per-display/per-corner
  placement. Drag-out is still open (ADR-0009).
- Phase 3 phone upload (`app/src-tauri/src/lan.rs`, `phone.html`): axum server that
  advertises `http://nottco.local/` with mDNS, prefers port 80, and falls back to 8080,
  an OS-chosen port, or the IP URL. The server is upload-only and capped (64 MB per
  file, 96 MB per request, 20 files per request, 200 files / 2 GB per run); a plain
  HTML + ES5 phone page sends one XHR per file, and uploads auto-convert (optional)
  into the normal timestamped batch. No token: LAN uploads are accepted by design
  (ADR-0011).
- Ten-minute idle auto-stop and temp-upload cleanup: the listener and mDNS name are
  withdrawn when no request arrives, the page is told with `phone-stopped`, the current
  run folder is deleted on a clean exit, and crash leftovers are swept after 24 hours.
- New app icon (`app/src-tauri/app-icon.svg`): the lower half of the green diamond, a
  rounded downward triangle, folded into origami facets with crease lines. No lettering or
  separate arrow. Generated into every Tauri icon size.
- `docs/08-design.md` records the menu-driven 300 x 210 direction and why the
  menu is native rather than HTML.
- CI now checks the app crate on Windows (`fmt`, `clippy`, `test`), builds the
  frontend and runs `npm audit --omit=dev`, and runs `cargo audit` on the app
  crate (PR #10).
- Single-instance guard: a second launch focuses the running window instead of
  starting another server (PR #13).
- Phone sheet tells Windows users to allow Drop Station in Windows Firewall if
  the phone cannot connect (PR #14).
- Triangle mark replaces the amber square above "Drop HEIC"; the square is kept
  for reference at `app/src-tauri/reference/amber-square-icon.svg` (PR #7).
- Taskbar app icon scaled uniformly to 1.05 so it fills the slot better (PR #6).

- Native title-bar menu now includes `About Drop Station <version>` with a native message
  dialog showing the app version and no-cloud/telemetry note (audit L4).
- Windows release policy: ship **unsigned** with published SHA256 checksums and explicit
  SmartScreen notice instead of buying a certificate (ADR-0013, closes audit H5).
  `release/Drop Station/` is a portable folder (exe + licence + notices); installer hashes
  are in `docs/09-release.md` and `docs/releases/v0.1.0.md`.
- Phone upload temp cleanup now removes **every** run folder created in the session on a
  clean exit, so Stop → Start no longer leaves the previous run's staging files until the
  24-hour sweep (audit L7). `run_id` naming and `clean_stale` are unchanged.
- Native drag-out for result rows (`app/src-tauri/src/dnd.rs`, ADR-0012): pointer-dragging
  an `OK` / `SKIP` row starts a copy-only OS drag via the `drag` 2.2 crate on Windows
  (OLE `DoDragDrop`/`CF_HDROP`) and Linux (GTK drag source). Paths are validated in Rust
  (absolute, existing file, bounded count, safe text); `S` / `C` / `Open` remain fallbacks.

### Fixed

- Batch folders on Windows were named in UTC because `jiff` lacked a time-zone database.
  Enabling `tzdb-bundle-platform` restores the local-time name.
- A rebuilt exe kept the previous icon because `build.rs` did not watch `icons/icon.ico`.
  It now declares `rerun-if-changed`, so regenerated icons are always re-embedded.
- Keep the core crate clean under current stable Rust: copy modification times with
  `std::fs::FileTimes` instead of deprecated `filetime` calls, and split RGBA pixels with
  `slice::as_chunks` to satisfy the newer Clippy lint.
- LAN uploads: concurrent requests are capped at two, session file/byte slots are
  reserved atomically before writing, and early-start failures clean up their
  listener, mDNS name and temp folder (PR #11).
- File-manager commands validate paths before calling `explorer`/`xdg-open`, and an
  unplugged saved monitor index falls back to display 1 (PR #12).

- Keep the app crate green on Rust 1.100 CI: allow the deprecated
  `AtomicU64::fetch_update` at its two upload-cap call sites because the replacement
  `try_update` is newer than the declared Rust 1.88 MSRV.

### Changed

- Refreshed safe dependency versions for the v0.1.0 build: `tauri` / `tauri-build`
  and the JavaScript CLI 2.13.1, `tokio` 1.54.2, `qrcode` 0.15.0, `mdns-sd` 0.23.0,
  `heifer` 1.6.2 (core and app lockfiles), `dependency-review-action` 5.0.1, and
  `action-semantic-pull-request` 6.1.4. The Tauri refresh dropped the transitive
  `chrono` lock entry, leaving three allowed `cargo audit` warnings. Major Dependabot
  bumps (`vite` 8, `walkdir` 3, `dirs` 7, `actions/checkout` 7, `actions/setup-node` 7)
  are deferred until after v0.1.0. Final v0.1.0 state documented in
  `docs/10-final-state.md`.
- `CLAUDE.md` now records the owner's code voice, the PR workflow, and the rule
  that the agent commits or pushes only when the owner asks in that session.
- Display name changed to **Drop Station**. Technical names (`heic-drop` crate,
  CLI and bundle id) are unchanged.
- The desktop design moved from a 1990s terminal menu to a compact widget, then
  to a much smaller 300 x 210 widget whose settings live in a native right-click
  menu. See `docs/08-design.md`.

## [0.1.0] - 2026-12-10

### Added

- Phase 0: project overview, architecture, roadmap, implementation plan,
  how-it-works, testing, security threat model, glossary, and nine ADRs.
- Phase 1: `core/` conversion engine and `heic-drop` CLI.
  - Pure-Rust HEIC decode with `heifer` 1.3.
  - JPEG q95 4:4:4, lossless WebP, and lossless PNG output.
  - EXIF, ICC (Display P3), orientation, and file-modified time preserved.
  - Atomic `.part` -> rename writes; one bad file fails one job.
  - Bounded worker pool; results written to
    `Desktop\HEIC Converted\<timestamp>\`.
  - 16 unit tests; verified on the owner's 316-photo corpus: **316/316**
    converted, 0 failed, 121.0 s at 4 workers, 412.5 MB peak RAM on a 40-file
    sample.
- MIT licence (copyright 2026 znott).
- Line-by-line code notes in `docs/code/` and a Phase 1 audit in `docs/audits/`.

### Fixed

- `ensure_within` accepted a path containing `..` because `Path::starts_with`
  looked only at the prefix. It now strips the batch prefix and checks every
  remaining component is `Normal` (audit B1).
- JPEG writing used the RGB buffer even when the source had a real alpha
  channel. It now selects RGBA only when alpha is in use (audit B4).
- Added a zero-file guard so the progress percentage cannot divide by zero
  (audit B6).

### Security

- Replaced `chrono` with `jiff` 1.1 after RUSTSEC-2026-0543; `cargo audit` is
  clean.
- Output writes are confined to the batch folder; upload names are sanitised;
  reserved Windows names are rejected.
- Oversized files are rejected before they are read (70 MB test), and the
  decoder is pure Rust with `#![forbid(unsafe_code)]`.
