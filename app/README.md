# app/ — Tauri 2 desktop shell (Phase 2)

The window is a thin shell around `core/`. It collects paths, fills a
`ConvertOptions`, calls `heic_drop_core::convert_batch` on a blocking thread, and
streams one progress event per finished file back to the page. No conversion
logic lives here.

The window is a fixed **300 × 400 borderless widget**: a 16 px rounded panel, near-black
surface, one flat amber accent, compact rows and small controls. No gradients, no glow.
It opens in the bottom-right corner of a chosen monitor. The direction and the research
behind it are in [docs/08-design.md](../docs/08-design.md).

## Screen placement

- Rust places the window bottom-right of display 1 at startup (`place_on_monitor` in
  `src-tauri/src/lib.rs`), 16 logical px from the screen edges.
- The `Screen` row (click, `←`/`→`, or `M`) cycles connected displays and moves the
  window immediately.
- The choice is stored in `localStorage` as `dropstation.screen`; an unplugged display
  falls back to the first one because the Rust side clamps the index.
- Coordinates use the monitor's **work area** and scale factor, so the panel sits above
  the taskbar and mixed-DPI displays are handled by the OS rather than assumed.

## Layout

```
app/
├─ package.json           npm scripts: dev, build, tauri
├─ index.html             single window
├─ vite.config.js         fixed port 1420, Rust excluded from the watcher
├─ src/
│  ├─ main.js             UI: menu, drop target, progress, results, screen picker
│  └─ styles.css          widget styling: rounded panel, amber accent, system sans
└─ src-tauri/
   ├─ Cargo.toml
   ├─ build.rs
   ├─ tauri.conf.json     window size, transparency, bundle id, icons
   ├─ capabilities/       main window may use core + dialog only
   └─ src/
      ├─ main.rs          process entry
      └─ lib.rs           commands: convert, place_window, reveal, open_folder, copy_text
```

`server.rs` and `dnd.rs` from the original plan land in Phase 3 and the
drag-out follow-up. Until then the results list offers **Show**, **Copy path**
and **Open folder** as the fallbacks ADR-0009 requires.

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
```

Vite serves the page on <http://localhost:1420>; the Tauri CLI starts it and
opens the native window. Changes under `src/` reload instantly without
recompiling Rust.

## Rules

- The UI never touches the filesystem; it calls Rust commands.
- No analytics, no remote fonts, no third-party scripts.
- The window closes the server when it closes (no orphan listener) — applies
  once Phase 3 adds the receiver.
- Drag-out to the desktop is still required before Phase 2 is "done"
  (ADR-0009); the current pass ships the list plus reveal/open/copy.
