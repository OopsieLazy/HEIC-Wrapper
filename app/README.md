# app/ — Tauri 2 desktop shell (Phases 2–3)

The window is a thin shell around `core/`. It collects paths, fills a
`ConvertOptions`, calls `heic_drop_core::convert_batch` on a blocking thread, and
streams one progress event per finished file back to the page. No conversion
logic lives here.

The window is a fixed **300 × 210 borderless widget**: a 16 px rounded panel, near-black
surface, one flat amber accent, and no gradients or glow. Every setting lives in a
**native title-bar menu**, so the body stays a drop target and result list. The direction
and the research behind it are in [docs/08-design.md](../docs/08-design.md).

## The title-bar menu

Right-click the title bar, click `⋮`, or click the footer meta label. Rust rebuilds the
menu from the page's current state on every open, so the check marks are always true.

| Item | What it does |
| --- | --- |
| `Phone upload` | starts/stops the LAN receiver |
| `Add photos…` / `Add folder…` | native dialog |
| `Format` | JPEG / WebP / PNG |
| `Quality (JPEG)` | 100 / 95 / 90 / 85 / 80 |
| `Display` | one entry per connected monitor |
| `Corner` | bottom-right / bottom-left / top-right / top-left |
| `Save to` | Desktop default, `Choose folder…`, current custom root |
| `Settings` | overwrite, open when done, auto-convert phone sends |
| `Convert now` / `Clear list` | disabled when not applicable |
| `About Drop Station <version>` | native message dialog with version and no-cloud note |
| `Quit Drop Station` | `app.exit(0)`, handled in Rust |

Item ids are stable: `phone`, `files`, `folder`, `format:*`, `quality:*`, `display:*`,
`corner:*`, `save:*`, `settings:*`, `convert`, `clear`, `about`, `quit`. Everything except `quit` and `about`
is emitted to the page as `menu-action`; the page owns the settings and persists them in
`localStorage` under `dropstation.*`.

## Display placement

- Rust places the window bottom-right of display 1 at startup (`place_on_monitor` in
  `src-tauri/src/lib.rs`), 16 logical px from the work-area edges.
- `Display` and `Corner` move it immediately and the choice is remembered.
- Coordinates use the monitor's **work area** and scale factor, so the panel sits above
  the taskbar and mixed-DPI displays are handled by the OS rather than assumed.
- An unplugged display cannot strand the window: Rust clamps an out-of-range index, and
  the page resets the saved index after placement.

## Phone upload

`src-tauri/src/lan.rs` is an axum server that advertises `nottco.local` with mDNS and
listens on port 80 (or 8080, or an OS-chosen port):

- The phone URL is `http://nottco.local/`; the sheet also shows an IP fallback for phones
  that cannot resolve `.local`.
- Open to the LAN by design, with no token. The server is upload-only: no route reads,
  lists or downloads a file, so a stranger can only receive an upload slot (ADR-0011).
- `src-tauri/src/phone.html` is the plain HTML + ES5 phone page. It is compiled into the
  binary with `include_str!` and sends one XHR per file to a relative `upload` URL.
- Uploads are HEIC/HEIF only, with a real `ftyp`/brand check, 64 MB per file, 96 MB per
  request, 20 files per request, and 200 files / 2 GB per server run.
- Files land under `%TEMP%\dropstation-uploads\<run>\`, written as `.part` then renamed.
  The current run is removed on a clean exit; older leftovers are swept after 24 hours.
- Ten minutes without a request stops the server and withdraws the name; the page listens
  for `phone-stopped` and turns the button off.
- `src-tauri/app-icon.svg` is the source for the green half-diamond download mark: a
  rounded downward triangle folded into origami facets with crease lines and no lettering;
  `npx tauri icon src-tauri/app-icon.svg` regenerates every platform size.
- The server emits `phone-upload` with the saved paths; the page adds them to the list
  and, if auto-convert is on, converts the set once after a 500 ms quiet period.
- `Stop` closes the listener and withdraws the mDNS name. Closing the sheet only hides
  it; the server keeps running.

## Layout

```
app/
├─ package.json           npm scripts: dev, build, tauri
├─ index.html             single window: title bar, drop/list, footer, phone sheet
├─ vite.config.js         fixed port 1420, Rust excluded from the watcher
├─ src/
│  ├─ main.js             UI: menu actions, list, placement, conversion, phone
│  └─ styles.css          widget styling: rounded panel, amber accent, system sans
└─ src-tauri/
   ├─ Cargo.toml          tauri, dialog, clipboard, axum, tokio, qrcode, rand
   ├─ build.rs
   ├─ tauri.conf.json     window size, transparency, bundle id, icons
   ├─ capabilities/       main window may use core + dialog only
   └─ src/
      ├─ main.rs          process entry
      ├─ lib.rs           commands: convert, place_window, reveal, open_folder,
      │                   copy_text, show_menu; native menu builder
      ├─ lan.rs           phone server, upload validation, QR code
      └─ phone.html       phone page (plain HTML + ES5)
```

Drag-out lives in `src-tauri/src/dnd.rs` (ADR-0012): pointer-dragging a finished `OK` /
`SKIP` row starts a native copy drag through the `drag` 2.2 crate. The results list still
offers **S** (show), **C** (copy path) and **Open** as the required fallbacks.

## Prerequisites on this machine (verified 2026-12-11)

| Tool | Version | Status |
| --- | --- | --- |
| Rust (MSVC) | 1.96.0 | installed |
| Visual Studio Build Tools | 2022 | installed |
| WebView2 Runtime | 158.0.4370.61 | installed |
| Node / npm | 20.20.2 / 10.8.2 | installed |
| Tauri CLI | 2.13.0 | npm dev dependency |

## Commands

```sh
cd app
npm install
npm run tauri dev      # development window with hot reload
npm run tauri build    # installer
npm run build          # front-end build only
```

Vite serves the page on <http://localhost:1420>; the Tauri CLI starts it and
opens the native window. Changes under `src/` reload instantly without
recompiling Rust.

## Rules

- The UI never touches the filesystem; it calls Rust commands.
- No analytics, no remote fonts, no third-party scripts.
- The phone server never returns a file and never logs a file's contents.
- Drag-out to the desktop is copy-only and keeps reveal/open/copy as fallbacks
  (ADR-0009); a real drop on Windows and Linux still needs a manual check.
