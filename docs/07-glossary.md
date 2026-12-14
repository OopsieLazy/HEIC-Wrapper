# 07 — Glossary

Plain-English definitions for every term used in this repo.

| Term | Meaning |
| --- | --- |
| **HEIC / HEIF** | The photo format iPhones use. Same family: HEIF is the container, HEIC is the HEVC-coded variant. Files end in `.heic` or `.heif`. |
| **HEVC / H.265** | The video-style compression inside a HEIC. Great quality per byte, but patent-encumbered and not universally supported. |
| **JPEG / JPG** | The universal web image format. Lossy. Safe default. |
| **WebP** | A newer web format from Google. Can be lossy or lossless. This build writes it **losslessly**. Supported by all modern browsers. |
| **PNG** | Lossless image format. Large files. Good for editing, bad for page weight. |
| **Lossy / lossless** | Lossy throws away some data to shrink the file (JPEG is lossy). Lossless keeps everything (PNG, and WebP in this build). |
| **Quality (q)** | A 1–100 knob for JPEG. Higher = better looking, bigger file. q95 is visually near-lossless for photos. Ignored by PNG and by lossless WebP. |
| **Chroma subsampling** | How much colour detail is stored. `4:2:0` blurs colour edges; `4:4:4` keeps full colour. We use 4:4:4 for sharp edges. |
| **EXIF** | Metadata stored in the photo: date taken, camera, orientation, GPS. We preserve it. |
| **ICC profile** | A file describing the colour space (e.g. Display P3, sRGB). Without it, iPhone photos can look dull. We preserve it. |
| **Display P3** | The wider colour space iPhones shoot in. Looks correct only if the profile travels with the image. |
| **Orientation tag** | An EXIF field saying "rotate this photo". If we bake in the rotation we must reset it to `1`, or it rotates twice. |
| **Atomic write** | Write to a temporary `.part` file, then rename. A crash never leaves a half-written image. |
| **Batch** | One drop or one phone session. Gets its own timestamped folder. |
| **Tauri** | A framework for native desktop apps: Rust backend + the operating system's webview for the UI. Small binaries, fast start. |
| **WebView2 / WebKitGTK** | The system components Tauri uses to render the UI on Windows / Linux. Not a bundled browser. |
| **Tauri command** | A Rust function the UI can call, e.g. `convert_batch`. |
| **axum** | A small, fast Rust web server library. Used only for the phone upload page. |
| **Localhost / LAN** | `localhost` is this PC. LAN is the local Wi-Fi/Ethernet network (`192.168.x.x`). |
| **QR code** | A scannable square that opens the phone page. It encodes the short LAN address, `http://nottco.local/`. |
| **mDNS** | Multicast DNS. It lets a phone find `nottco.local` on the same Wi-Fi without a DNS server. |
| **PIN** | A short code required in tunnel mode, because the LAN page has no token. |
| **Cloudflare Tunnel (`cloudflared`)** | A program that gives a public HTTPS address for a service running on your PC, without opening router ports. Optional and off by default. |
| **GitHub Pages** | Static file hosting. It cannot run code or reach your PC, so it is not part of the runtime. |
| **Static hosting** | Serving fixed files (HTML/CSS/images). No server-side logic. |
| **ADR** | Architecture Decision Record. A short note explaining a choice, the alternatives, and the consequences. |
| **Vertical slice** | A small feature that works end to end, so it can be judged. |
| **Corpus** | The set of real test photos in `HEIC/`. |
| **Cold start** | Time from double-click to a usable window. |
| **Native drag-out** | Dragging a file from the app into another app using the OS drag-and-drop system. Browsers cannot do this; native apps can. |
| **Sidecar** | A separate helper program bundled next to the app. |
| **LGPL / GPL / MIT / Apache** | Software licences. MIT/Apache are permissive; LGPL/GPL add obligations if you distribute the binary. |
| **Git-ignore** | A list of files git must never track. Personal photos and secrets live here. |
