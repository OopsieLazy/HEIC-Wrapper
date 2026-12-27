# Drop Station

A small, fast, **native** Windows + Linux app that turns iPhone HEIC photos into
website-ready images — from a folder you drag in, or from your phone over your own
Wi-Fi.

- Native desktop app (Tauri 2 + Rust), not a web app.
- Converts HEIC → JPEG / WebP / PNG, keeps EXIF, colour profile and file dates.
- Phone uploads go straight to your PC over your own Wi-Fi. No cloud, no third-party
  service.
- Output lands in `Desktop\HEIC Converted\<timestamp>\`, never inside this repo.

## Status

**Final v0.1.0 state (2026-12-23):** merged on `main` at `424b8c9` (PR #33); `main` CI
run #63 is green; final Windows artifacts are built and hash-verified. The `v0.1.0` tag
and GitHub Release are the remaining owner-gated publication step. See
[docs/10-final-state.md](docs/10-final-state.md).

**Phase 1 — conversion engine, done (2026-12-10).** The GUI-free `core/` crate and its
`heic-drop` CLI convert real photos today.

**Phase 2 — desktop shell, built (2026-12-12; Windows drag-out verified 2026-12-17,
Linux drop test open).** `app/` is a 300 × 210 borderless widget with a native title-bar
menu. It opens in any corner of any connected display, converts from the same engine,
lists every file, and lets a finished row be dragged out as a copy; `S` / `C` / `Open`
stay as fallbacks (ADR-0009, ADR-0012).

**Phase 3 — phone upload, built (2026-12-12; owner-confirmed real-phone upload
2026-12-14).** A phone on the same Wi-Fi opens `http://nottco.local/` (or scans the QR)
and sends HEIC photos; uploads land in a timestamped batch on the PC. The receiver stops
after ten idle minutes, and its temp copies are removed when the app exits.

Phase 1 evidence on the owner's 316-photo corpus:

| Check | Result |
| --- | --- |
| Files converted | **316 / 316**, 0 failed |
| Time | 121.0 s final run, 4 workers (~383 ms/file) |
| Peak RAM | 412.5 MB on a 40-file sample |
| Metadata | EXIF + ICC + orientation 1 on every JPEG |
| Formats | JPEG q95 4:4:4, lossless WebP, lossless PNG |
| Tests | 17 core + 15 app unit tests; clippy clean; `cargo audit` 0 vulnerabilities |

The original Python converter is preserved in `legacy/` and is not used by the app.

The desktop app keeps the technical name `heic-drop` in the crate, binary and bundle id.
"Drop Station" is the display name.

## Try the converter now

```sh
cd core
cargo build --release
./target/release/heic-drop "C:\Users\you\Pictures\Photos"
./target/release/heic-drop "C:\Users\you\Pictures\Photos" --format webp
./target/release/heic-drop "C:\Users\you\Pictures\Photos" --format png --out "D:\Web"
```

It converts a file or a whole folder, including subfolders. WebP is lossless in this
version, so `--quality` only affects JPEG (ADR-0008).

## Start here

| Document | What it answers |
| --- | --- |
| [docs/00-overview.md](docs/00-overview.md) | What are we building and why? |
| [docs/01-architecture.md](docs/01-architecture.md) | How do the pieces fit together? |
| [docs/02-roadmap.md](docs/02-roadmap.md) | What gets built, in what order? |
| [docs/03-implementation.md](docs/03-implementation.md) | How the code is organised |
| [docs/04-how-it-works.md](docs/04-how-it-works.md) | Plain-English user flow |
| [docs/05-testing.md](docs/05-testing.md) | How we prove it works |
| [docs/06-security.md](docs/06-security.md) | What can go wrong, and the guards |
| [docs/07-glossary.md](docs/07-glossary.md) | Plain-English definitions |
| [docs/08-design.md](docs/08-design.md) | The small widget, and why it avoids AI defaults |
| [10-final-state.md](docs/10-final-state.md) | Final v0.1.0 state, artifacts and open items |
| [docs/09-release.md](docs/09-release.md) | Build, verify, sign-off and owner-gated release steps |
| [docs/adr/](docs/adr/) | Why each big choice was made |
| [docs/audits/](docs/audits/) | Senior-engineer review per phase |
| [docs/code/](docs/code/) | Line-by-line module explanations |
| [docs/pr/](docs/pr/) | One record per PR, plus its squash message |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How a change gets from a branch to `main` |
| [SECURITY.md](SECURITY.md) | How to report a problem, and the design commitments |
| [CHANGELOG.md](CHANGELOG.md) | What changed, newest first |
| [CLAUDE.md](CLAUDE.md) | The working agreement for this repo |

## Build and check

```sh
cd core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo audit
cargo build --release

# real corpus (local only; HEIC/ is git-ignored)
cargo test --release --test corpus -- --ignored --nocapture
```

The desktop app lives in `app/`:

```sh
cd app && npm install
cd app && npm run tauri dev      # development window
cd app && npm run tauri build    # installer
```

It opens in the bottom-right corner of display 1. Right-click the title bar (or click
`⋮`) for Format, Quality, Display, Corner, Save to and Settings. Window size is fixed at
300 × 210 and the frame is borderless by design (see [docs/08-design.md](docs/08-design.md)).

## Licence

MIT. See [LICENSE](LICENSE). Copyright (c) 2026 znott. Third-party crate licences are
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
