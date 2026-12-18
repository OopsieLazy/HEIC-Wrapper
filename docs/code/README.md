# Code explanations

The owner asked for every change explained "as if I'm a newbie, preferably line by
line." Source comments should explain **why**; this folder explains **what**, in order.

## Convention

One file per source module, named after it:

```
docs/code/core-decode.md
docs/code/core-encode.md
docs/code/core-paths.md
docs/code/app-server.md
```

Each entry:

```
### src/decode.rs
Line 12  `pub fn decode(...)` — the entry point. Takes raw bytes so the desktop drop
         and the phone upload share one path.
Line 18  `.with_max_pixels(100_000_000)` — refuses a 10-gigapixel "image" before it can
         allocate memory. Phone uploads are untrusted.
```

## Rules

- Explain the line's purpose and the reason for it, not a restatement of syntax.
- Call out anything surprising (a cast, a platform check, a retry).
- When a whole block is boilerplate (imports, derives), say so in one line instead of
  padding.
- Keep it in sync with the code in the same pass. Stale explanations are worse than
  none.

## Index

Phase 1 modules:

| File | Covers |
| --- | --- |
| [core-lib.md](core-lib.md) | `core/src/lib.rs` — public API, `CoreError` |
| [core-options.md](core-options.md) | `core/src/options.rs` — formats, limits, worker default |
| [core-paths.md](core-paths.md) | `core/src/paths.rs` — output root, sanitising, atomic write |
| [core-scan.md](core-scan.md) | `core/src/scan.rs` — folder walking, video count |
| [core-decode.md](core-decode.md) | `core/src/decode.rs` — decoder limits, metadata |
| [core-encode.md](core-encode.md) | `core/src/encode.rs` — JPEG/WebP/PNG, EXIF/ICC |
| [core-meta.md](core-meta.md) | `core/src/meta.rs` — orientation rewrite, mtime |
| [core-job.md](core-job.md) | `core/src/job.rs` — planning, workers, failure policy |
| [core-report.md](core-report.md) | `core/src/report.rs` — report and progress shapes |
| [core-main.md](core-main.md) | `core/src/main.rs` — `heic-drop` CLI |
| [core-tests.md](core-tests.md) | `core/tests/corpus.rs` — real-corpus test |

Phase 2 and 3 modules:

| File | Covers |
| --- | --- |
| [app-lib.md](app-lib.md) | `app/src-tauri/src/lib.rs` — commands, native menu, placement, wiring |
| [app-dnd.md](app-dnd.md) | `app/src-tauri/src/dnd.rs` — native drag-out path validation and command |
| [app-lan.md](app-lan.md) | `app/src-tauri/src/lan.rs` — phone server, upload checks, mDNS name, QR |
| [app-phone-page.md](app-phone-page.md) | `app/src-tauri/src/phone.html` — the plain phone page |
| [app-ui.md](app-ui.md) | `app/index.html`, `app/src/main.js`, `app/src/styles.css` — the widget |
