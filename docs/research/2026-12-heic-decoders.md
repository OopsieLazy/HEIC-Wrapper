# Research — HEIC decoding and phone transfer (2026-12-10)

## Question

What is the smallest, fastest, most defensible way to (a) decode iPhone HEIC on Windows
and Linux and (b) get photos from a phone to a PC without a cloud service?

## TL;DR

- Use a **pure-Rust HEIC decoder** (`heifer`, with `heic-rs` as a bake-off) to avoid a C
  toolchain and LGPL/GPL obligations.
- Use a **local HTTP page** for the phone. GitHub Pages is static and cannot be part of
  the runtime.
- A **Cloudflare Tunnel** is the only sane way to reach the PC from outside the LAN, and
  it must stay optional.

## Findings

### 1. HEIC decoders for Rust

| Crate | Version seen | Licence | Build | Notes |
| --- | --- | --- | --- | --- |
| `heifer` | 1.3.0 | MIT OR Apache-2.0 | pure Rust, `forbid(unsafe_code)` | HEIC + AVIF, `image` integration, pixel/memory limits, MSRV 1.88 |
| `heic-rs` | 0.1.5 | MIT OR Apache-2.0 | pure Rust | very fast, young, iPhone grid/10-bit support claimed |
| `libheif-rs` | 3.0.0 | MIT wrapper; libheif LGPL; codec plugins GPL in practice | C toolchain / vcpkg / CMake or `embedded-libheif` | mature, heavier, licence obligations if distributed |

Verified with `cargo info` on this machine, not just from a blog.

### 2. Static hosting reality check

- **GitHub Pages** publishes static files only. No server-side code, no request-time
  logic, no connection to a home PC.
- **Cloudflare** can front a static site, but cannot reach a PC unless `cloudflared`
  runs on that PC and holds an outbound tunnel.
- **Cloudflare Tunnel** works for this. Caveats: quick tunnels are explicitly for
  testing, free-plan request bodies are capped around 100 MB, and exposing a home
  service needs auth.
- Therefore: the app is the server; the website is irrelevant to the runtime.

### 3. Prior art for LAN transfer

LocalSend (open source, Flutter + Rust) uses a REST protocol over HTTP/HTTPS on port
53317, UDP multicast discovery, QR codes, and a browser page for devices without the
app. It confirms the pattern:

- one side runs an HTTP server,
- a QR code removes typing,
- a token/PIN prevents drive-by uploads,
- self-signed TLS is used for encryption but browsers warn, so plain HTTP is acceptable
  for a short-lived local file picker.

We do **not** need multicast discovery: there is exactly one receiver, chosen by QR.

### 4. Native drag-and-drop

- HTML5 drag-and-drop cannot start an OS-level file drag out of a browser/webview.
- Windows uses OLE `DoDragDrop` + `CF_HDROP`.
- Linux uses GTK drag sources (XDND / Wayland data device).
- Conclusion: spike it; ship reveal/open first (ADR-0006).

## Recommendation

1. Phase 1: implement `core` with `heifer`; benchmark `heic-rs` on the corpus.
2. Phase 3: axum server + one-page phone form + QR + token.
3. Phase 4: optional `cloudflared` with PIN and limits.
4. Never put GitHub Pages in the runtime path.

## Sources

- heifer: https://crates.io/crates/heifer · https://docs.rs/heifer
- heic-rs: https://crates.io/crates/heic-rs · https://github.com/tbraun96/heic-rs
- libheif-rs: https://crates.io/crates/libheif-rs · https://github.com/Cykooz/libheif-rs
- libheif: https://github.com/strukturag/libheif
- Tauri 2: https://v2.tauri.app/
- GitHub Pages limits: https://docs.github.com/pages
- Cloudflare Tunnel: https://developers.cloudflare.com/tunnel/
- Cloudflare quick tunnels: https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/do-more-with-tunnels/trycloudflare/
- LocalSend protocol: https://github.com/localsend/protocol

## Open questions for Phase 1

- Does `heifer` decode every file in the real corpus, including 10-bit and tiled?
- Which encoder produces a website-acceptable WebP without pulling in `libwebp`?
- How much of EXIF/ICC survives PNG and WebP in the chosen crates?
