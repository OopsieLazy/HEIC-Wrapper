# 03 — Implementation

This is the build plan for the code. It is deliberately concrete so Phase 1 can start
without another design meeting.

## Target repository layout

```
heic-converter/
├─ CLAUDE.md
├─ README.md
├─ docs/
├─ core/                      Rust library + CLI (no GUI)
│  ├─ Cargo.toml
│  ├─ src/
│  │  ├─ lib.rs               public API
│  │  ├─ main.rs              CLI wrapper
│  │  ├─ options.rs           OutputFormat, ConvertOptions
│  │  ├─ paths.rs             output root, batch dir, name sanitising
│  │  ├─ scan.rs              find HEIC/HEIF, skip videos
│  │  ├─ decode.rs            HEIC bytes → pixels + metadata
│  │  ├─ encode.rs            pixels → JPEG/WebP/PNG bytes
│  │  ├─ meta.rs              EXIF / ICC / orientation / mtime
│  │  ├─ job.rs               one file, atomic write
│  │  └─ report.rs            BatchReport, FileOutcome, errors
│  └─ tests/
│     ├─ corpus.rs            runs against ../HEIC (ignored if absent)
│     └─ fixtures/            tiny, licence-clean HEIC samples
├─ app/                       Tauri 2 shell
│  ├─ package.json
│  ├─ index.html
│  ├─ src/                    UI (vanilla TS first; framework only if needed)
│  └─ src-tauri/
│     ├─ Cargo.toml
│     ├─ tauri.conf.json
│     └─ src/
│        ├─ main.rs
│        ├─ lib.rs            Tauri builder, commands
│        ├─ commands.rs       convert_batch, reveal, start_receiver…
│        ├─ server.rs         axum app + QR
│        └─ dnd.rs            native drag-out / reveal
└─ legacy/                    old Python converter (reference)
```

Keep `core` GUI-free. That is what lets us test 316 photos from the terminal before any
window exists, and what makes the phone upload reuse exactly the same pipeline.

## Conversion pipeline (one file)

```
read bytes
  → sniff container (HEIC/HEIF)
  → decode to RGB/RGBA  (heifer; limits: max pixels, max memory)
  → apply rotation, reset EXIF orientation to 1
  → encode (JPEG q95 4:4:4 | WebP q90 | PNG)
  → re-attach EXIF + ICC profile
  → write <name>.part
  → flush (best effort)
  → atomic replace <name>.<ext>
       Unix:    std::fs::rename (replaces silently)
       Windows: MoveFileExW(MOVEFILE_REPLACE_EXISTING), or tempfile::persist
                (plain rename FAILS if the destination exists — audit A1)
  → copy source mtime
```

Rules:

- **Atomic:** never write the final name directly. A crash leaves only `.part`.
- **Skip existing:** if the target exists and `overwrite == false`, return `Skipped`.
- **Collisions:** `IMG_1.jpg`, `IMG_1_2.jpg`, `IMG_1_3.jpg` inside the same batch.
- **Mirror subfolders** when the input is a directory; flatten when it is a file list.
- **Do not follow symlinks** while walking a dropped folder (`walkdir` default). A link
  could point outside the batch and produce surprising writes.
- **One bad file never stops the batch.** It becomes an `Error` entry.

## Public API sketch

```rust
pub enum OutputFormat { Jpeg, Webp, Png }

pub struct ConvertOptions {
    pub format: OutputFormat,
    pub quality: u8,        // 1..=100, JPEG/WebP only
    pub overwrite: bool,
    pub workers: usize,     // default: available_parallelism() - 1
}

pub struct FileOutcome {
    pub source: PathBuf,
    pub target: Option<PathBuf>,
    pub status: Status,     // Ok | Skipped | Error
    pub message: Option<String>,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

pub struct BatchReport {
    pub batch_dir: PathBuf,
    pub files: Vec<FileOutcome>,
    pub elapsed: Duration,
}

pub fn convert_batch(
    inputs: &[PathBuf],
    out_root: &Path,
    opts: &ConvertOptions,
    progress: impl Fn(Progress) + Sync,
) -> BatchReport;
```

## Naming and paths

- Output root: `dirs::desktop_dir() / "HEIC Converted"`.
- Batch dir: `<root>/<YYYY-MM-DD_HHMM>`; on collision append `-2`, `-3`.
- Output name: source stem + new extension, sanitised:
  - strip `\ / : * ? " < > |` and control characters,
  - trim dots/spaces at the end (Windows rule),
  - cap the stem at 120 chars,
  - if the sanitised name is empty, use `image`,
  - if the stem is a Windows reserved device name (`CON`, `PRN`, `AUX`, `NUL`,
    `COM1`–`COM9`, `LPT1`–`LPT9`, case-insensitive), prefix it with `_` (audit A4).
- Never resolve `..` outside the batch dir. Reject absolute paths from the phone.

## Configuration

Stored in the OS app-config folder, never in the repo:

```
Windows: %APPDATA%\heic-drop\config.json
Linux:   ~/.config/heic-drop/config.json
```

```json
{
  "last_format": "jpeg",
  "jpeg_quality": 95,
  "webp_quality": 90,
  "overwrite": false,
  "server_port": 47832,
  "auto_stop_minutes": 10
}
```

## Phone server contract

- Bind only while the receiver is on; stop on button or idle timeout.
- URL shape: `http://<lan-ip>:<port>/u/<32-hex-token>`.
- **LAN IP choice:** prefer the private IPv4 (10/8, 172.16/12, 192.168/16) of the
  interface that owns the default route. Ignore VPN, Hyper-V, Docker and loopback
  adapters. If more than one candidate remains, show a picker (audit A6).
- Routes: `GET /u/<token>` (page), `POST /u/<token>/upload` (multipart). Nothing else.
  No route returns file bytes.
- Response headers: `Referrer-Policy: no-referrer`, `Cache-Control: no-store`,
  `X-Content-Type-Options: nosniff`, a self-only `Content-Security-Policy`.
- Limits checked **before** decode: files per batch, bytes per file, total bytes,
  pixels, memory.
- Wrong/expired token → `404`. Oversized upload → `413`. Bad multipart → `400`.

## Metadata by format

| Format | EXIF | ICC | Notes |
| --- | --- | --- | --- |
| JPEG | full | full | `img-parts` inserts APP1/APP2; first-class path |
| PNG | best effort | best effort | `iCCP` / `eXIf` chunks; verify in Phase 1 |
| WebP | best effort | best effort | RIFF chunks; verify in Phase 1 |

Do not claim "metadata preserved" for a format until the Phase 1 test proves it
(audit A3).

## Dependencies (candidate versions, verified in Phase 1)

| Crate / package | Version | Use | Verified? |
| --- | --- | --- | --- |
| `heifer` | 1.3 | HEIC/HEIF decode, pure Rust | existence + licence ✅ |
| `heic-rs` | 0.1 | decoder bake-off | existence ✅ |
| `image` | 0.25 | pixel buffer + PNG/WebP encode | known |
| `img-parts` | 0.3 | JPEG EXIF/ICC segment injection | to verify |
| `kamadak-exif` | 0.6 | read EXIF fields | to verify |
| `walkdir` | 2 | folder walking (no symlink follow) | known |
| `dirs` | 6 | Desktop path resolution with fallbacks | known |
| `rayon` or `tokio` | — | bounded parallelism | known |
| `tempfile` / `windows` | — | atomic replace, Windows `MoveFileExW` | audit A1 |
| `tauri` | 2 | desktop shell | toolchain ✅ |
| `tauri-plugin-single-instance` | 2 | one window/server per user | audit A5 |
| `axum` | 0.8 | local upload server | known |
| `qrcode` | 0.14 | QR in the UI | known |
| `local-ip-address` | 0.6 | LAN IP detection | to verify |
| `rand` | 0.8 | 128-bit session token | known |
| `thiserror` / `anyhow` | — | errors | known |

Rule: add a crate only when the standard library or an existing dependency cannot do
the job. Every new crate is a supply-chain and licence decision.

## Performance budget

| Metric | Budget | How measured |
| --- | --- | --- |
| Cold start | < 1 s | stopwatch from launch to window visible |
| Per 12 MP HEIC | < 400 ms | corpus benchmark |
| 316 photos | < 2 min | full corpus run |
| Peak RAM | < 500 MB | Task Manager during corpus run |
| Installer | < 15 MB | built artefact size |

## Coding conventions

- `rustfmt` + `clippy -D warnings` in CI.
- Errors: `thiserror` in `core`, `anyhow` only at the app boundary.
- No `unwrap()` on user input or file I/O; `expect()` only for proven invariants.
- No blocking file I/O on the UI thread; convert on a worker pool.
- Every public item has a doc comment. Every module has a `//!` header.
- Comments explain **why**, not what. The line-by-line "what" lives in `docs/code/`.

## Explanation convention (owner requirement)

For every pass, add one file per changed module under `docs/code/`, e.g.
`docs/code/core-decode.md`, shaped like:

```
### src/decode.rs
Line 12  `pub fn decode(...)` — entry point. Takes raw bytes so the phone upload and
         the desktop drop use the same path.
Line 18  `Options::new().with_max_pixels(...)` — refuses absurd images before they
         can allocate gigabytes (phone uploads are untrusted).
...
```

This is how "explain every line like I'm a newbie" is delivered without bloating source
comments.

## Build and check commands (Phase 1)

```sh
cd core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --release -- "../HEIC" --out "$HOME/Desktop/HEIC Converted/manual" --format jpeg
```

## What Phase 1 does **not** do

No window, no server, no tray icon, no installer. Those are Phases 2–5. This keeps the
first pass small enough to review properly.
