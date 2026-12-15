# 01 — Architecture

## The shape

```
┌────────────────────────────── PC (Windows / Linux) ──────────────────────────────┐
│                                                                                  │
│  ┌──────────────────────────── HEIC Drop (Tauri 2) ────────────────────────────┐  │
│  │                                                                             │  │
│  │  UI  ── HTML/CSS/TS in the OS webview (WebView2 / WebKitGTK)                │  │
│  │   │                                                                         │  │
│  │   ▼                                                                         │  │
│  │  Rust core (`core/`, no GUI)                                                 │  │
│  │   ├─ paths      Desktop\HEIC Converted\<timestamp>\ + safe names (ADR-0004) │  │
│  │   ├─ scan       walk folders, skip videos and symlinks                      │  │
│  │   ├─ decode     heifer (pure Rust HEIC), size/pixel/memory caps (ADR-0002)  │  │
│  │   ├─ encode     JPEG q95 4:4:4 / WebP lossless / PNG        (ADR-0005/0008) │  │
│  │   ├─ meta       EXIF + ICC re-attached, orientation = 1, mtime copied       │  │
│  │   ├─ job        bounded workers, atomic .part → rename, panic isolation     │  │
│  │   ├─ server     axum on LAN, mDNS + QR + limits  (ADR-0003/0011)            │  │
│  │   └─ dnd        scrollable results list + drag-out/copy    (ADR-0009)       │  │
│  │                                                                             │  │
│  └─────────────────────────────────────────────────────────────────────────────┘  │
│                                                                                  │
└───────────────▲──────────────────────────────────────────────▲───────────────────┘
                │ same Wi-Fi (default)                         │ optional
                │ http://nottco.local/                         │ cloudflared
                │                                              │
        ┌───────┴────────┐                            ┌────────┴─────────┐
        │ Phone browser  │                            │ Cloudflare edge  │
        │ iOS / Android  │                            │ https://…        │
        └────────────────┘                            └──────────────────┘
```

## Components and responsibilities

| Component | Responsibility | Must not do |
| --- | --- | --- |
| **UI** (webview) | Show queue, progress, format picker, QR, scrollable results list | Touch the filesystem directly |
| **paths** | Resolve Desktop + batch folder, sanitise names, prove confinement | Write outside the output root |
| **scan** | Find `.heic`/`.heif`, mirror relative folders, count videos | Follow symlinks or open files |
| **decode** | HEIC bytes → upright RGBA pixels + EXIF/ICC | Encode or save |
| **encode** | Pixels + metadata → JPEG/WebP/PNG bytes | Decide filenames |
| **meta** | Reset EXIF orientation, copy mtime | Guess colour profiles |
| **job** | Concurrency, progress events, atomic writes, panic isolation | Block the UI thread |
| **server** | Phone page, upload, mDNS name, limits | Serve the filesystem |
| **dnd** | List drag-out (copy) and reveal-in-folder fallbacks | Move or delete the batch copy |

## Data flows

### A. Desktop folder drop

1. User drops a folder/files on the window.
2. UI sends paths to Rust (`convert_batch` command).
3. `paths` creates `Desktop\HEIC Converted\2026-12-10_1432\`.
4. `queue` walks the input, keeps `.heic`/`.heif`, skips `.mov`/`.mp4`, and mirrors
   relative subfolders into the batch folder.
5. Each job: size check → read → decode with limits (`irot`/`imir` already applied) →
   reset EXIF orientation to 1 → encode → attach EXIF/ICC → write `.part` → rename →
   copy mtime.
6. Progress events stream to the UI; failures are collected, not fatal. A panic in the
   decoder is caught at the worker boundary and becomes one failed row.
7. Result: batch folder + per-file status (ok / skipped / error).

### B. Phone upload

1. User clicks **Receive from phone**. The app binds to the LAN interface, advertises
   `nottco.local` with mDNS, and shows a QR code and the URL.
2. Phone opens `http://nottco.local/` (or the IP fallback); the page lists no files, only
   a picker and a format choice.
3. Phone POSTs multipart to `/upload`.
4. Server validates size, count, run cap and pixel limits; writes to a temp file.
5. The same convert pipeline runs; output goes to a new timestamped batch folder.
6. Server can auto-close after N idle minutes or when the user clicks **Stop**.

### C. Optional tunnel (Phase 4)

`cloudflared` runs as a separate process and forwards a public hostname to
`localhost:47832`. The app does not start it automatically. When tunnel mode is on, a
PIN is mandatory because the listener is otherwise open to the LAN by design.

## Core modules (shipped in Phase 1)

The GUI-free crate `core/` is the whole product engine. The desktop app and the phone
server are thin front ends over it.

| Module | Public pieces | Job |
| --- | --- | --- |
| `lib.rs` | `convert_batch`, `convert_one`, `CoreError`, re-exports | Small public surface; `#![forbid(unsafe_code)]` |
| `options.rs` | `ConvertOptions`, `OutputFormat` | Format, quality, overwrite, workers, file/pixel/memory caps |
| `paths.rs` | `output_root`, `create_batch_dir`, `sanitize_stem`, `write_atomic` | Destination rules and safe names |
| `scan.rs` | `scan`, `ScannedFile` | Recursive discovery, video count, no symlink following |
| `decode.rs` | `decode_heic`, `DecodedImage` | Container sniff, metadata, limited decode, buffer check |
| `encode.rs` | `encode_image` | JPEG/WebP/PNG, RGB vs RGBA, EXIF/ICC injection |
| `meta.rs` | `exif_upright`, `copy_mtime` | The two metadata details encoders ignore |
| `job.rs` | `convert_batch`, `convert_one` | Planning, worker pool, atomic write, panic isolation |
| `report.rs` | `BatchReport`, `FileOutcome`, `Progress`, `Status` | The shape the UI renders |
| `main.rs` | `heic-drop` binary | CLI for testing and manual runs |

## Why these choices

| Choice | Reason | Rejected alternative |
| --- | --- | --- |
| Tauri 2 | ~8–10 MB, sub-second start, native DnD, one Rust codebase | Electron (~120 MB, slow), Python/PySide (packaging pain) |
| Pure-Rust HEIC (`heifer`) | no C toolchain, MIT/Apache, memory limits | `libheif` (LGPL + GPL codec plugins, C build) |
| Local axum server | phone needs zero install; LAN is fast and private | native phone app (10× work), third-party cloud (privacy) |
| Output on Desktop | easy to find, never pollutes the repo | inside project (owner rejected) |
| Per-batch format | one-off needs differ (web vs archive) | hard-coded format |

## Boundaries and invariants

- **One output root only:** `Desktop\HEIC Converted\`. Nothing is written elsewhere
  except OS temp files that are deleted.
- **No network egress** except the local server and an explicitly enabled tunnel.
- **The UI never owns state.** Rust is the source of truth; the UI renders events.
- **Every write is atomic.** A crash can leave a `.part` file, never a truncated image.
- **Every target is confined.** Names are sanitised component by component, and
  `ensure_within` rejects any remaining `..`, root or drive prefix (Phase 1 finding B1).
- **Originals are never modified or deleted.**

## Failure modes and responses

| Failure | Response |
| --- | --- |
| Corrupt HEIC | Mark that file failed, continue batch |
| Unsupported variant | Try fallback decoder; if still failing, report clearly |
| Disk full | Stop batch, keep finished files, surface the error |
| Phone disconnects | Upload fails cleanly, no partial image kept |
| Port already in use | Pick the next free port, show it in the QR |
| Firewall blocks LAN | Show a plain-language hint with the exact rule to allow |
| Two batches same minute | Append `-2`, `-3` to the folder name |

## Runtime dependencies

| Dependency | Phase | Notes |
| --- | --- | --- |
| Rust stable | 0 | installed: 1.96 |
| Node + npm | 1 | installed: 20.20 / 10.8 |
| WebView2 | 1 | installed on this PC: 158 |
| Visual Studio Build Tools | 1 | installed (MSVC linker) |
| `cloudflared` | 4 | optional, user-installed |

## Linux notes (unverified until Phase 5)

- WebKitGTK and its dev packages are required to build.
- XDND (X11) and the Wayland drag protocol differ; the drag-out implementation must cover
  both (ADR-0009).
- AppImage is the lowest-friction distributable; `.deb` is a bonus.

## Repository layout (core is actual; `app/` is planned)

```
app/                  Tauri shell + UI
core/                 conversion library + CLI (testable without a GUI)
  src/
    lib.rs            public API + CoreError
    options.rs        ConvertOptions, OutputFormat
    paths.rs          output root, batch folder, sanitising, atomic write
    scan.rs           folder walking, video counting
    decode.rs         heifer wrapper, limits, metadata
    encode.rs         JPEG/WebP/PNG + EXIF/ICC injection
    meta.rs           orientation rewrite, mtime copy
    job.rs            planning + worker pool
    report.rs         BatchReport, FileOutcome, Progress
    main.rs           `heic-drop` CLI
  tests/corpus.rs     real-corpus run (ignored by default)
docs/                 this documentation
legacy/               original Python converter (reference only)
```
