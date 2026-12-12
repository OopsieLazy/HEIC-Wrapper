# 06 — Security and privacy

The app handles **personal photos** and will run a **network listener**. That combination
deserves a written threat model, even for a personal tool.

Phase 1 has no network yet. What it does have is the part every later feature reuses:
untrusted file input, a decoder, a filesystem writer, and output names. This document
records what is actually implemented, not only what is planned.

## What we are protecting

| Asset | Why it matters |
| --- | --- |
| Photos | private; may contain people, locations, metadata |
| The PC | the app runs with the user's file permissions |
| The local network | other devices must not be able to browse the PC |
| The output folder | must not be writable by a stranger on the LAN |

## Threat model

| # | Threat | Impact | Mitigation | Phase 1 status |
| --- | --- | --- | --- | --- |
| T1 | Anyone on the Wi-Fi finds the port and uploads junk | disk fill, nuisance | random 128-bit token; server only runs while receiving; auto-stop | planned (Phase 3) |
| T2 | Stranger downloads files via the server | data leak | server has **no read/download route**; it only accepts uploads | planned (Phase 3) |
| T3 | Path traversal in a filename (`../../evil`) | overwrite system files | sanitise each name/component, strip separators, confine to batch dir | **implemented + tested** |
| T4 | Pixel bomb / decompression bomb | RAM exhaustion, crash | max file bytes before read; max pixels + max memory in decoder | **implemented** |
| T5 | Malicious HEIC exploits the decoder | code execution | pure-Rust decoder, `#![forbid(unsafe_code)]`, limits, updates | **implemented** |
| T6 | Tunnel exposes the app to the internet | public attack surface | off by default, PIN required, token rotation, user can stop it | planned (Phase 4) |
| T7 | Token leaks via shoulder-surfing the QR | unauthorised upload | per-session token, short life, stop invalidates it | planned (Phase 3) |
| T8 | Malware reads the output folder | data leak | out of scope; rely on OS permissions / disk encryption | accepted |
| T9 | Supply-chain crate compromise | code execution | minimal dependencies, `cargo audit`, committed lockfile, review new crates | **implemented** |
| T10 | Secrets committed to git | leak | `.gitignore`, no secrets in code, audit before every commit | **implemented** |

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

### Symlinks

Folder walking uses `walkdir` with `follow_links(false)`, and entries whose file type is
a symlink are skipped explicitly. A dropped folder cannot redirect the walk into a
network share or a system directory.

### Output confinement

The only write location is the batch folder under the output root. The scan excludes the
output root, so a run cannot re-convert its own output. Originals are opened read-only.

### Supply chain

- `cargo audit` runs against the committed `Cargo.lock`; current result: **clean**.
- `chrono` was removed when the audit flagged it unmaintained (RUSTSEC-2026-0543) and
  replaced with `jiff`.
- Dependencies are deliberately few and chosen for pure-Rust builds. No C toolchain and
  no `libwebp` (see ADR-0008).
- New crates are a licence and supply-chain decision, not an automatic convenience.

### Secrets

- `.gitignore` excludes `.env`, keys, PEM files, `secrets/`, personal photos (`HEIC/`)
  and output (`converted/`).
- No token, API key or personal absolute path exists in the source.
- `gitleaks` is **not installed** on this machine. The Phase 1 pass therefore used a
  manual scan (`git status`, review of every new file) and must not claim an automated
  secret scan. Install `gitleaks` before a public release.

## Server rules (non-negotiable, Phase 3+)

1. Bind only while the user has the receiver **on**.
2. Require the session token on every request; wrong token → `404`.
3. Only accept `POST` to the upload route. No directory listing, no file download.
4. Reject uploads above the configured size/count/pixel limits **before** decode.
5. Rotate the token each session; invalidate on stop.
6. Auto-stop after the configured idle period.
7. Never log file contents, tokens, or GPS. Log counts and errors only.
8. If tunnel mode is on, require a PIN in addition to the token.

The upload path will write each request to a temp file with a server-generated name,
never a client-supplied one, then hand that path to `convert_one`. The batch folder name
is always generated locally (`YYYY-MM-DD_HHMM`).

## What we deliberately do not build

- No account system, no cloud sync, no analytics, no telemetry.
- No "open this port permanently" option.
- No remote shell or file browser.
- No auto-update that downloads and runs code without consent.

## Phone page hardening (Phase 3)

- No inline third-party scripts; the page is self-contained.
- `Content-Security-Policy` limited to self.
- No `eval`, no remote fonts.
- Upload progress only; no preview of other users' files.
- The page is served only from the PC, so it dies when the app closes.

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
- [x] Size and pixel limits enforced **before** decode.
- [x] `cargo audit` clean, no exceptions needed.
- [x] No secret, token, or personal path in git (manual scan; `gitleaks` unavailable).
- [x] No unsafe code in `core` (`#![forbid(unsafe_code)]`).
- [x] Decoder panic becomes one failed file, not a crash.
- [ ] No `0.0.0.0` bind without token. — no server yet; recheck in Phase 3.
- [ ] No second route that returns file bytes. — no server yet; recheck in Phase 3.
- [ ] Automated secret scan (`gitleaks`) — install before public release.
