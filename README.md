# HEIC Drop

A small, fast, **native** Windows + Linux app that turns iPhone HEIC photos into
website-ready images — from a folder you drag in, or from your phone over your own
Wi-Fi.

- Native desktop app (Tauri 2 + Rust), not a web app.
- Converts HEIC → JPEG / WebP / PNG, keeps EXIF, colour profile and file dates.
- Phone uploads will go straight to your PC. No cloud, no third-party service.
- Output lands in `Desktop\HEIC Converted\<timestamp>\`, never inside this repo.

## Status

**Phase 1 — conversion engine, done (2026-12-10).** The GUI-free `core/` crate and its
`heic-drop` CLI convert real photos today. The desktop window (Phase 2) and phone upload
(Phase 3) are next; they will call the same engine.

Phase 1 evidence on the owner's 316-photo corpus:

| Check | Result |
| --- | --- |
| Files converted | **316 / 316**, 0 failed |
| Time | 121.0 s final run, 4 workers (~383 ms/file) |
| Peak RAM | 412.5 MB on a 40-file sample |
| Metadata | EXIF + ICC + orientation 1 on every JPEG |
| Formats | JPEG q95 4:4:4, lossless WebP, lossless PNG |
| Tests | 16 unit tests; clippy clean; `cargo audit` clean |

The original Python converter is preserved in `legacy/` and is not used by the app.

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

The desktop app will be added under `app/` in Phase 2:

```sh
cd app && npm install
cd app && npm run tauri dev
```

## Licence

MIT. See [LICENSE](LICENSE). Copyright (c) 2026 znott.
