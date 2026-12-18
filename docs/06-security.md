# 06 — Security and privacy

The app handles **personal photos** and now runs a **network listener** for phone upload.
That combination deserves a written threat model, even for a personal tool.

Phase 1 built the part every later feature reuses: untrusted file input, a decoder, a
filesystem writer, and output names. Phase 3 added the listener. This document records
what is actually implemented, not only what is planned.

## What we are protecting

| Asset | Why it matters |
| --- | --- |
| Photos | private; may contain people, locations, metadata |
| The PC | the app runs with the user's file permissions |
| The local network | other devices must not be able to browse the PC |
| The output folder | must not be writable by a stranger on the LAN |

## Threat model

| # | Threat | Impact | Mitigation | Status |
| --- | --- | --- | --- | --- |
| T1 | Anyone on the Wi-Fi finds the hostname and uploads junk | disk fill, nuisance | upload-only server; starts only while on; per-file/request/run caps; ten-minute idle stop | **implemented** |
| T2 | Stranger downloads files via the server | data leak | server has **no read/download route**; it serves the page and accepts uploads only | **implemented + verified** |
| T3 | Path traversal in a filename (`../../evil`) | overwrite system files | sanitise each name/component, strip separators, confine to batch dir | **implemented + tested** |
| T4 | Pixel bomb / decompression bomb | RAM exhaustion, crash | max file bytes before read; max pixels + max memory in decoder | **implemented** |
| T5 | Malicious HEIC exploits the decoder | code execution | pure-Rust decoder, `#![forbid(unsafe_code)]`, limits, updates | **implemented** |
| T6 | Tunnel exposes the app to the internet | public attack surface | off by default, PIN required, user can stop it | planned (Phase 4) |
| T7 | The mDNS name is discoverable on the LAN | reveals that the upload form exists | form is upload-only; nothing on it reads the PC | accepted (ADR-0011) |
| T8 | Malware reads the output folder | data leak | out of scope; rely on OS permissions / disk encryption | accepted |
| T9 | Supply-chain crate compromise | code execution | minimal dependencies, `cargo audit`, committed lockfile, review new crates | **implemented** |
| T10 | Secrets committed to git | leak | `.gitignore`, no secrets in code, audit before every commit | **implemented** |
| T11 | Uploaded staging copies linger in `%TEMP%` | privacy, disk | run folder removed on a clean exit; crash leftovers swept after 24 h | **implemented + verified** |

## Controls that exist in code today

### Input size before allocation

`convert_one` reads `fs::metadata` and compares `len()` with `max_file_bytes` (64 MB)
**before** `fs::read`. A 70 MB file was tested: rejected in 0.0 s, no large allocation.
A phone upload will hit the same check once the server writes a temp file.

### Decoder limits

`decode_heic` builds `heifer::Options` with:

- `max_pixels` = 64,000,000 (covers a 48 MP sensor with headroom),
- `max_memory_bytes` = 512 MB per file,
- `max_threads` = 1 (parallelism happens across files, so four workers do not each try
  to use every core).

The decoder is pure Rust and the crate forbids unsafe code. After decoding, the RGBA
buffer length is proven to equal `width × height × 4`; a mismatch is an error, not a
panic later inside an encoder.

### Panic isolation

A panic while converting one file is caught at the worker boundary with
`catch_unwind(AssertUnwindSafe(..))` and turned into a normal `Error` outcome. One
hostile file cannot take down the batch or the process. This is defence in depth, not a
substitute for fixing the underlying bug.

### Path confinement

Every output name is built by us:

1. Each subfolder component and the file stem go through `sanitize_stem`:
   - `\ / : * ? " < > |` and control characters become `_`,
   - trailing dots/spaces removed,
   - 120-character cap,
   - empty → `image`,
   - Windows device names (`CON`, `NUL`, `COM1`…) get a `_` prefix.
2. Collisions are resolved case-insensitively, so Windows cannot merge two names.
3. `ensure_within` strips the batch root and requires every remaining component to be a
   normal name. It rejects `..`, root prefixes and drive prefixes.

The first version used only `Path::starts_with`. A unit test proved it accepted
`/tmp/batch/../secret.jpg`. That was fixed before Phase 1 closed (audit finding B1).

### Atomic writes

Output is written as `<name>.part`, flushed, then renamed. A crash leaves a `.part`
file, never a half-written image. On Windows, where rename cannot replace an existing
file, the code removes the old file and retries once. A failed write cleans up its
`.part`.

### Native drag-out command

`app/src-tauri/src/dnd.rs` is the only path from a result row to the OS drag:

- `start_drag` accepts a bounded list (at most 20 paths), rejects empty input, and runs
  every path through `check_path_text` (no `"`, no control characters/NUL/newlines).
- Each path must be absolute and an existing regular file (`is_absolute`, `metadata`,
  `is_file`). A directory, missing file or relative path is refused before `drag` is
  called.
- The drag uses `DragMode::Copy`, so dropping never moves or deletes the batch copy. The
  command stays behind the Tauri invoke allow-list; it is not a plugin permission.
- No shell or command string is built from the paths; the `drag` crate passes structured
  shell items (Windows) or URIs (GTK) to the OS.

### Symlinks

Folder walking uses `walkdir` with `follow_links(false)`, and entries whose file type is
a symlink are skipped explicitly. A dropped folder cannot redirect the walk into a
network share or a system directory.

### Output confinement

The only write location is the batch folder under the output root. The scan excludes the
output root, so a run cannot re-convert its own output. Originals are opened read-only.

### Phone listener controls (Phase 3, amended by ADR-0011)

`app/src-tauri/src/lan.rs` starts the server only when the user turns phone upload on.

- **Address:** the server advertises `nottco.local` with mDNS, so the phone types
  `http://nottco.local/`. It prefers port 80 (no port in the URL), then 8080, then an
  ephemeral port. If mDNS fails, the sheet shows the IP URL instead.
- **Bind:** `0.0.0.0` (IPv4) on the chosen port, so the phone can reach the PC. The first
  start may show the Windows Firewall prompt for the TCP port and UDP 5353.
- **Routes:** `GET /` (the phone page), `POST /upload`. There is no route that returns a
  file, lists a folder or reads anything from disk.
- **Open by design:** there is no token. The owner accepts LAN uploads while the listener
  is on (ADR-0011); the mitigation is that the server is upload-only and capped, not that
  the URL is secret.
- **Body limit:** an axum `DefaultBodyLimit` of 96 MB caps the whole request. Each file
  is separately capped at 64 MB, and at most 20 files are kept per request.
- **Run caps:** one server run accepts at most 200 files / 2 GB, so a forgotten listener
  cannot be filled indefinitely. Over the cap the server returns `429`.
- **Content check:** the name must end in `.heic`/`.heif` **and** bytes 4–8 must be
  `ftyp` **and** bytes 8–12 must be a known HEIF brand (`heic`, `heix`, `hevc`, `hevx`,
  `heim`, `heis`, `hevm`, `hevs`, `mif1`, `msf1`). A renamed JPEG, ZIP or text file is
  rejected (verified: text `.HEIC` → `400`, 1 rejected, nothing written).
- **Names:** the client name is only a hint. `sanitize_stem` cleans the stem,
  `unique_target` reserves a free name while a mutex-held set is locked, and the bytes go
  to `<name>.part` before a rename. Two concurrent requests cannot pick the same target.
- **Location:** `%TEMP%\dropstation-uploads\<run>\`, one folder per run, not the Desktop
  output root. The page receives the saved paths and converts them through the same core
  decoder and its limits.
- **Stop:** `Stop` closes the listener and withdraws the mDNS record, so `nottco.local`
  stops resolving (verified).
- **Idle stop:** ten minutes without a request closes the listener and withdraws the name,
  and emits `phone-stopped` so the window turns the receiver off. Verified with a temporary
  short limit; the name stopped resolving.
- **Cleanup:** a clean app exit deletes every run folder created by the app session
  (including earlier runs after Stop → Start). Folders left by a crash are removed at a
  later start once they are older than 24 hours. Verified: the current run folder
  disappeared after the window closed; a unit test covers removing multiple run folders.

### Supply chain

- `cargo audit` runs against the committed `Cargo.lock`; current result (2026-12-17):
  **no vulnerabilities, four allowed unmaintained warnings** in the transitive lock
  graph: `chrono` 0.4.46 (RUSTSEC-2026-0543), `zbus_names` 4.3.5
  (RUSTSEC-2026-0371), `zvariant` 5.15.1 (RUSTSEC-2026-0370) and `zvariant_derive`
  5.15.1 (RUSTSEC-2026-0372). The `zbus` crates come through
  `tauri-plugin-single-instance`; `chrono` is a leftover lock entry from the Tauri
  dependency stack, not a direct dependency. None is a vulnerability advisory; monitor
  for a fixed upstream release.
- Direct use of `chrono` was removed when the audit first flagged it and replaced with
  `jiff`. The transitive copy stays until the Tauri dependency stops enabling it.
- Dependencies are deliberately few and chosen for pure-Rust builds. No C toolchain and
  no `libwebp` (see ADR-0008).
- New crates are a licence and supply-chain decision, not an automatic convenience.

### Secrets

- `.gitignore` excludes `.env`, keys, PEM files, `secrets/`, personal photos (`HEIC/`)
  and output (`converted/`).
- No API key, credential or personal absolute path exists in the source.
- `gitleaks` is **not installed** on this machine. The Phase 1 pass therefore used a
  manual scan (`git status`, review of every new file) and must not claim an automated
  secret scan. Install `gitleaks` before a public release.

## Server rules (non-negotiable, Phase 3+)

1. Bind only while the user has the receiver **on**. ✅
2. Keep the server upload-only: no read, list, download or shell route. ✅
3. Only accept `POST` to the upload route. No directory listing, no file download. ✅
4. Reject uploads above the configured size/count limits **before** writing, and above
   the decoder's pixel/memory limits before allocation. ✅
5. Cap a server run at 200 files / 2 GB; `Stop` closes the listener and withdraws the
   mDNS name. ✅
6. Auto-stop after ten idle minutes; delete the run's temp folder on exit. ✅
7. Never log file contents, tokens, or GPS. Log counts and errors only. ✅ (the dev log
   prints the port and an idle-stop line)
8. If tunnel mode is on, require a PIN. ⬜ Phase 4

The upload path writes each request to a per-run temp folder with a server-cleaned name,
never a raw client-supplied path, then hands the saved paths to the page and the same
`convert_one`/`convert_batch` core. The batch folder name is always generated locally
(`YYYY-MM-DD_HHMM`).

## What we deliberately do not build

- No account system, no cloud sync, no analytics, no telemetry.
- No "open this port permanently" option.
- No remote shell or file browser.
- No auto-update that downloads and runs code without consent.

## Phone page hardening (Phase 3)

- No third-party scripts; the page is a single self-contained HTML file compiled into the
  binary with `include_str!`.
- No `eval`, no remote fonts, no images loaded from other hosts.
- ES5 only, one XHR per file, relative upload URL so the page works at any mount path.
- Upload status only; the page never renders a preview of any file.
- The page is served only while the desktop app is running.

The served page sends a strict `Content-Security-Policy` on every response:
`default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src
'self'; img-src 'self' data:; base-uri 'none'; form-action 'self'; frame-ancestors
'none'`. The page is a single inline style and inline script, so `'unsafe-inline'` is
scoped to those two directives; no external script, style, image or connection is
allowed. Responses also carry `X-Content-Type-Options: nosniff`, `Referrer-Policy:
no-referrer` and `Cache-Control: no-store`. The desktop page has its own CSP in
`tauri.conf.json`.

## Tunnel guidance (Phase 4)

- `cloudflared` is a **separate** program the user installs and runs.
- The app prints the exact command; it does not run it silently.
- Prefer a named tunnel with an access policy over a quick `trycloudflare.com` URL.
- Document that Cloudflare sees traffic metadata, even though it is TLS-terminated at the
  edge.
- Recommend turning the tunnel off when not travelling.

## Privacy statement (for the README)

> Drop Station converts photos on your own computer. It does not upload them to any
> service. The phone page is served by your PC over your local network. The only
> exception is if you explicitly enable the optional Cloudflare Tunnel.

## Audit checks (run every pass)

- [x] Filename sanitising has tests for `..`, absolute paths, reserved Windows names.
- [x] Size and pixel limits enforced before decode.
- [x] `cargo audit` reports no vulnerabilities; four allowed transitive unmaintained
      warnings (`chrono`, `zbus_names`, `zvariant`, `zvariant_derive`) are recorded above.
- [x] Third-party crate licences are attributed in `THIRD_PARTY_NOTICES.md`; every
      resolved crate has a licence expression (no `cargo-deny` binary on this machine,
      so the scan used `cargo metadata`).
- [x] No secret, key, or personal path in git (manual scan; `gitleaks` unavailable).
- [x] No unsafe code in `core` (`#![forbid(unsafe_code)]`).
- [x] Decoder panic becomes one failed file, not a crash.
- [x] No `0.0.0.0` bind without a compensating control. — the phone server binds only
      while on, is upload-only, and caps each run at 200 files / 2 GB (ADR-0011).
- [x] No second route that returns file bytes. — only `GET /` and `POST /upload`.
- [x] No route can read, list or download; a request for a random path returns `404`.
- [x] A renamed non-HEIC is rejected before write.
- [x] Idle auto-stop. — ten minutes without a request closes the listener and withdraws
      the name; the run folder is removed on exit.
- [ ] Automated secret scan (`gitleaks`) — install before public release.
