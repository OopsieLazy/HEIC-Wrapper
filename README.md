# HEIC Drop

A small, fast, **native** Windows + Linux app that turns iPhone HEIC photos into
website-ready images — from a folder you drag in, or from your phone over your own
Wi-Fi.

- Native desktop app (Tauri 2 + Rust), not a web app.
- Converts HEIC → JPEG / WebP / PNG, keeps EXIF, colour profile and file dates.
- Phone uploads go straight to your PC. No cloud, no third-party service.
- Output lands in `Desktop\HEIC Converted\<timestamp>\`, never inside this repo.

## Status

**Phase 0 — documentation and decisions.** No application code yet. The original
Python converter is preserved in `legacy/` and is not used by the app.

## Start here

| Document | What it answers |
| --- | --- |
| [docs/00-overview.md](docs/00-overview.md) | What are we building and why? |
| [docs/01-architecture.md](docs/01-architecture.md) | How do the pieces fit together? |
| [docs/02-roadmap.md](docs/02-roadmap.md) | What gets built, in what order? |
| [docs/03-implementation.md](docs/03-implementation.md) | How will the code be organised? |
| [docs/04-how-it-works.md](docs/04-how-it-works.md) | Plain-English user flow |
| [docs/05-testing.md](docs/05-testing.md) | How we prove it works |
| [docs/06-security.md](docs/06-security.md) | What can go wrong, and the guards |
| [docs/07-glossary.md](docs/07-glossary.md) | Plain-English definitions |
| [docs/adr/](docs/adr/) | Why each big choice was made |
| [CLAUDE.md](CLAUDE.md) | The working agreement for this repo |

## Build (once Phase 1 lands)

```sh
cd core && cargo test          # conversion library
cd app  && npm install         # desktop UI dependencies
cd app  && npm run tauri dev   # run the native app
```

## Licence

Not chosen yet. Treat as private until the owner decides (see `docs/00-overview.md`).
