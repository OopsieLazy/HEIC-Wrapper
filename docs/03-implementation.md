# 03 — Implementation

This is how the code is actually built. Phase 1 shipped the GUI-free `core/` crate and
its CLI; Phase 2 added the Tauri shell and Phase 3 the phone server.

## Repository layout (Phase 1)

```
heic-converter/
├─ CLAUDE.md
├─ LICENSE                    MIT, copyright "znott"
├─ README.md
├─ docs/
├─ core/                      Rust library + CLI (no GUI, `#![forbid(unsafe_code)]`)
│  ├─ Cargo.toml
│  ├─ src/
│  │  ├─ lib.rs               public API, CoreError, module re-exports
│  │  ├─ main.rs              `heic-drop` CLI wrapper
│  │  ├─ options.rs           OutputFormat, ConvertOptions, worker default
│  │  ├─ paths.rs             output root, batch dir, sanitising, atomic write
│  │  ├─ scan.rs              find HEIC/HEIF, count videos, skip symlinks
│  │  ├─ decode.rs            HEIC bytes → RGBA + EXIF/ICC, decoder limits
│  │  ├─ encode.rs            RGBA → JPEG/WebP/PNG + EXIF/ICC injection
│  │  ├─ meta.rs              EXIF orientation rewrite, mtime copy
│  │  ├─ job.rs               batch planning, worker pool, panic isolation
│  │  └─ report.rs            BatchReport, FileOutcome, Progress
│  └─ tests/
│     └─ corpus.rs            real-corpus run against ../HEIC (ignored by default)
├─ app/                       Tauri 2 shell (Phase 2)
│  ├─ index.html
│  ├─ src/                    UI (vanilla TS first; framework only if needed)
│  └─ src-tauri/
│     └─ src/
│        ├─ lib.rs            Tauri builder, commands: convert, reveal, open_folder, menu
│        ├─ dnd.rs            native drag-out command + path validation (ADR-0012)
│        ├─ lan.rs            phone server, upload caps, mDNS, QR
│        └─ phone.html        self-contained ES5 phone page
└─ legacy/                    old Python converter (reference only)
```

Keep `core` GUI-free. That is what let Phase 1 convert 316 photos from the terminal
before any window existed, and what will make the phone upload reuse exactly the same
pipeline.

## Conversion pipeline (one file)

```
check size on disk                 (reject before any allocation)
  → skipped if target exists and overwrite is off
  → read bytes
  → sniff container (HEIC/HEIF brands)
  → read EXIF/ICC, rewrite EXIF orientation to 1
  → decode to RGBA with limits      (heifer already applies irot/imir)
  → prove the RGBA buffer length matches width × height × 4
  → drop the compressed input bytes (free memory before encoding)
  → encode (JPEG q95 4:4:4 | WebP lossless | PNG lossless)
  → re-attach EXIF + ICC profile
  → write <name>.part
  → flush to disk
  → atomic rename to <name>.<ext>
       Unix:    std::fs::rename replaces silently
       Windows: rename fails if the target exists; remove the old file and retry once
  → copy the source mtime (a failure here is a warning, not a failed conversion)
```

Rules:

- **Atomic:** never write the final name directly. A crash leaves only `.part`.
- **Skip existing:** if the target exists and `overwrite == false`, return `Skipped`.
- **Collisions:** `IMG_1.jpg`, `IMG_1_2.jpg`, `IMG_1_3.jpg` inside the same batch.
  The check is case-insensitive so Windows cannot be fooled by `IMG_1` vs `img_1`.
- **Mirror subfolders** when the input is a directory; flatten when it is a file list.
- **Do not follow symlinks** while walking a dropped folder. A link could point outside
  the batch and produce surprising writes.
- **One bad file never stops the batch.** It becomes an `Error` entry. A decoder panic is
  caught at the worker boundary and also becomes one `Error` entry.

## Public API (as shipped)

```rust
pub enum OutputFormat { Jpeg, Webp, Png }

pub struct ConvertOptions {
    pub format: OutputFormat,
    pub quality: u8,            // 1..=100, JPEG only; ignored by WebP and PNG
    pub overwrite: bool,
    pub workers: usize,         // default: available_parallelism() - 1, capped at 4
    pub max_file_bytes: u64,    // default 64 MB, checked before read
    pub max_pixels: u64,        // default 64 MP
    pub max_memory_bytes: u64,  // default 512 MB, enforced by the decoder
}

pub struct FileOutcome {
    pub source: PathBuf,
    pub target: Option<PathBuf>,
    pub status: Status,         // Ok | Skipped | Error
    pub message: Option<String>,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub elapsed: Duration,
}

pub struct BatchReport {
    pub batch_dir: PathBuf,
    pub files: Vec<FileOutcome>,
    pub elapsed: Duration,
    pub videos: usize,
    pub unreadable: usize,
}

pub fn convert_batch(
    inputs: &[PathBuf],
    out_root: &Path,
    opts: &ConvertOptions,
    progress: impl Fn(Progress) + Sync,
) -> Result<BatchReport>;
```

`convert_batch` returns `Result<BatchReport>` because creating the batch folder can fail.
Per-file failures are **values** inside the report, not errors of the batch.

## Naming and paths

- Output root: `dirs::desktop_dir() / "HEIC Converted"`, with `~/Desktop` as a Linux
  fallback.
- Batch dir: `<root>/<YYYY-MM-DD_HHMM>`; on collision append `-2`, `-3`. The clock comes
  from `jiff` (local time).
- Output name: source stem + new extension, sanitised:
  - strip `\ / : * ? " < > |` and control characters,
  - trim dots/spaces at the end (Windows rule),
  - cap the stem at 120 chars,
  - if the sanitised name is empty, use `image`,
  - if the stem is a Windows reserved device name (`CON`, `PRN`, `AUX`, `NUL`,
    `COM1`–`COM9`, `LPT1`–`LPT9`, case-insensitive), prefix it with `_`.
- Subfolder components are sanitised one by one while the target is built.
- `ensure_within` strips the batch root and rejects any remaining non-normal component.
  A plain `Path::starts_with` was not enough: it accepts `batch/../secret.jpg` (audit B1).

## Settings and phone server (Phase 2+)

Settings are stored by the webview in `localStorage` under the `dropstation.*` keys, not in
a JSON file. The app remembers format, quality, overwrite, open-when-done, phone
auto-convert, the last output root, display and corner. Window placement is applied from
the menu and the display/corner choice is persisted.

Phone server contract (amended in Phase 3 by ADR-0011; idle stop in PR6):

- Bind only while the receiver is on; stop on the button or after ten idle minutes.
- URL shape: `http://nottco.local/` when mDNS works and port 80 is free. If port 80 is
  taken, `http://nottco.local:8080/`; if the OS picks a port, the same host with `:port`.
  If mDNS fails, `http://<lan-ip>/` or `http://<lan-ip>:<port>/`.
- **LAN IP choice:** `lan_ip()` asks the OS which local IPv4 it would use for an outbound
  route. It does not enumerate adapters or show a picker; the sheet shows the result and
  the IP fallback, so a wrong choice is visible.
- **Name:** advertise `nottco.local` with mDNS (`mdns-sd`), service `_http._tcp.local.`,
  instance `Drop Station`. A failed advertisement falls back to the IP URL; it never
  blocks uploads.
- Routes: `GET /` (the phone page), `POST /upload` (multipart). Nothing else. No route
  returns file bytes.
- Response headers: every response carries a strict CSP (`default-src 'none'`, inline
  script/style only), `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`
  and `Cache-Control: no-store` (audit H2, fixed in PR 0012). The desktop page has its own
  CSP in `tauri.conf.json`.
- Limits checked **before** decode: files per batch, bytes per file, total bytes,
  pixels, memory. The same `ConvertOptions` caps apply.
- A server run accepts at most 200 files / 2 GB. Over the run cap → `429`. Oversized
  upload → `413`. Bad multipart → `400`.
- Uploads wait in `%TEMP%\dropstation-uploads\<run>\`. Every run folder created in the
  session is deleted on a clean exit; folders older than 24 hours are swept at the next
  start.

## Drag-out (Phase 2, ADR-0009 / ADR-0012)

- `app/src-tauri/src/dnd.rs` exposes `start_drag(window, paths)`. It validates the paths
  (non-empty, at most 20, absolute, existing regular file, no quotes/control characters)
  and calls the `drag` 2.2 crate in copy mode.
- The page arms a pointer gesture on each `OK` / `SKIP` row; moving past 6 px invokes
  `start_drag` for that row's target path, and a normal click still reveals the file.
  Error rows are not draggable.
- `S` (show in folder), `C` (copy path), `Open` and row click remain always available
  fallbacks. A drag never moves or deletes the batch copy.

## Metadata by format (measured)

| Format | EXIF | ICC | Result |
| --- | --- | --- | --- |
| JPEG | full | full | 316/316 corpus outputs had both; orientation read back as 1 |
| PNG | full | full | 3/3 sample had both; chunk `eXIf` + `iCCP` via `img-parts` |
| WebP | full | full | 3/3 sample had both; RIFF `EXIF` + `ICCP` via `img-parts` |

JPEG has hard container limits: `img-parts` silently drops an ICC profile larger than
roughly 16.7 MB and an EXIF block larger than roughly 65 KB. Real phone photos are far
below both. The pixels still convert if a profile is dropped.

PNG and WebP write **RGB** when the alpha channel is unused. iPhone photos are opaque, so
this avoids a pointless alpha channel and makes PNG about 13% smaller (measured).

## Dependencies (actual, Phase 1)

| Crate | Version | Use |
| --- | --- | --- |
| `heifer` | 1.6 | HEIC decode, pure Rust, `heic` feature only |
| `image` | 0.25 | PNG + lossless WebP encoders, no decoders compiled |
| `jpeg-encoder` | 0.7 | JPEG q95 with 4:4:4 sampling |
| `img-parts` | 0.4 | EXIF/ICC chunk injection into JPEG/PNG/WebP |
| `walkdir` | 2 | folder walking, no symlink following |
| `dirs` | 6 | Desktop path resolution with fallbacks |
| `thiserror` | 2 | error enums in `core` |
| `clap` | 4 | CLI parsing |
| `jiff` | 1.1 | local timestamp for batch folder names |
| `tempfile` | 3 | test temp folders (dev only) |
| `drag` | 2.2 | native copy drag-out in the app shell (ADR-0012) |

`chrono` was removed after `cargo audit` flagged it unmaintained (RUSTSEC-2026-0543).
`jiff` is the replacement. The Tauri 2.13.1 refresh also dropped the leftover transitive
`chrono` lock entry. The standard library copies output modification times with
`std::fs::FileTimes` and `File::set_times`; no timestamp crate is needed.

Rule: add a crate only when the standard library or an existing dependency cannot do the
job. Every new crate is a supply-chain and licence decision. The full resolved
third-party attribution list lives in `THIRD_PARTY_NOTICES.md`; release and signing steps
live in `docs/09-release.md`.

## Performance (measured on the owner's machine)

| Metric | Budget | Phase 1 result |
| --- | --- | --- |
| Per 12 MP HEIC | < 400 ms | ~383 ms average (final run) |
| 316 photos | < 2 min | 121.0 s final run (112.8 s earlier), 4 workers |
| Peak RAM | < 500 MB | 412.5 MB on a 40-file sample |
| Cold start (CLI) | < 1 s | release binary starts immediately; GUI not built |
| Installer | < 15 MB | not built |

The worker cap matters. Each worker holds a full RGBA frame plus encoder buffers. Four
workers stayed under the RAM budget; using every core would trade a small speed win for a
large memory spike.

## Coding conventions

- `rustfmt` + `clippy -D warnings` in CI.
- One concern per branch and PR; Conventional Commits; squash merge (ADR-0010).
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
```

This is how "explain every line like I'm a newbie" is delivered without bloating source
comments.

## Build and check commands (Phase 1)

```sh
cd core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo audit
cargo build --release
./target/release/heic-drop "../HEIC" --out "$HOME/Desktop/HEIC Converted/manual"
```

Real-corpus test, on purpose:

```sh
cargo test --release --test corpus -- --ignored --nocapture
```

## What Phase 1 does **not** do

No window, no server, no tray icon, no installer. Those are Phases 2–5. This keeps the
first pass small enough to review properly.
