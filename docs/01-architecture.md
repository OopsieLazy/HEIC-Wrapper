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
│  │  Rust core                                                                  │  │
│  │   ├─ paths      Desktop\HEIC Converted\<timestamp>\       (ADR-0004)        │  │
│  │   ├─ decode     heifer (pure Rust HEIC)                   (ADR-0002)        │  │
│  │   ├─ encode     JPEG q95 4:4:4 / WebP 90 / PNG            (ADR-0005)        │  │
│  │   ├─ metadata   EXIF + ICC (Display P3) + orientation + mtime               │  │
│  │   ├─ queue      bounded workers, atomic .part → rename                      │  │
│  │   ├─ server     axum on LAN, QR + 128-bit token + limits  (ADR-0003)        │  │
│  │   └─ dnd        native drag-out, plus reveal/open/copy    (ADR-0006)        │  │
│  │                                                                             │  │
│  └─────────────────────────────────────────────────────────────────────────────┘  │
│                                                                                  │
└───────────────▲──────────────────────────────────────────────▲───────────────────┘
                │ same Wi-Fi (default)                         │ optional
                │ http://192.168.x.x:47832/u/<token>           │ cloudflared
                │                                              │
        ┌───────┴────────┐                            ┌────────┴─────────┐
        │ Phone browser  │                            │ Cloudflare edge  │
        │ iOS / Android  │                            │ https://…        │
        └────────────────┘                            └──────────────────┘
```

## Components and responsibilities

| Component | Responsibility | Must not do |
| --- | --- | --- |
| **UI** (webview) | Show queue, progress, format picker, QR, results | Touch the filesystem directly |
| **paths** | Resolve Desktop + batch folder, sanitise names | Write outside the output root |
| **decode** | HEIC bytes → RGB/RGBA pixels + metadata | Encode or save |
| **encode** | Pixels + metadata → JPEG/WebP/PNG bytes | Decide filenames |
| **metadata** | EXIF, ICC, orientation normalisation, mtime | Guess colour profiles |
| **queue** | Concurrency, progress events, atomic writes | Block the UI thread |
| **server** | Phone page, upload, token/PIN, limits | Serve the filesystem |
| **dnd** | OS drag-out and reveal-in-folder | Move or copy files itself |

## Data flows

### A. Desktop folder drop

1. User drops a folder/files on the window.
2. UI sends paths to Rust (`convert_batch` command).
3. `paths` creates `Desktop\HEIC Converted\2026-12-10_1432\`.
4. `queue` walks the input, keeps `.heic`/`.heif`, skips `.mov`/`.mp4`, and mirrors
   relative subfolders into the batch folder.
5. Each job: read → decode → orient → encode → attach EXIF/ICC → write `.part` → rename.
6. Progress events stream to the UI; failures are collected, not fatal.
7. Result: batch folder + per-file status (ok / skipped / error).

### B. Phone upload

1. User clicks **Receive from phone**. The app binds to the LAN interface, creates a
   fresh token, shows a QR code and the URL.
2. Phone opens `http://<lan-ip>:47832/u/<token>`; the page lists no files, only a
   picker and a format choice.
3. Phone POSTs multipart to the same token URL.
4. Server validates token, size, count and pixel limits; writes to a temp file.
5. The same convert pipeline runs; output goes to a new timestamped batch folder.
6. Server can auto-close after N idle minutes or when the user clicks **Stop**.

### C. Optional tunnel (Phase 4)

`cloudflared` runs as a separate process and forwards a public hostname to
`localhost:47832`. The app does not start it automatically. When tunnel mode is on, a
PIN is mandatory and the token is rotated per session.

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
- XDND (X11) and the Wayland drag protocol differ; the drag-out spike must cover both.
- AppImage is the lowest-friction distributable; `.deb` is a bonus.

## Repository layout (target)

```
app/                  Tauri shell + UI
core/                 conversion library + CLI (testable without a GUI)
docs/                 this documentation
legacy/               original Python converter (reference only)
```
