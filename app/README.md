# app/ — Tauri 2 desktop shell (Phase 2+)

This folder is intentionally empty of code in Phase 0. The converter must be proven in
`core/` first (Phase 1); a window on top of an unproven pipeline hides bugs.

## What will live here

```
app/
├─ package.json           npm scripts: dev, build, tauri
├─ index.html             single window
├─ src/                   UI: drop zone, format picker, progress, results
└─ src-tauri/
   ├─ Cargo.toml
   ├─ tauri.conf.json     window size, bundle id, icons
   └─ src/
      ├─ main.rs
      ├─ lib.rs           Tauri builder + plugin registration
      ├─ commands.rs      convert_batch, reveal, copy_path, receiver_start/stop
      ├─ server.rs        axum upload page + QR
      └─ dnd.rs           native drag-out spike, reveal fallback
```

## Prerequisites on this machine (verified 2026-12-10)

| Tool | Version | Status |
| --- | --- | --- |
| Rust (MSVC) | 1.96.0 | installed |
| Visual Studio Build Tools | 2022 | installed |
| WebView2 Runtime | 158.0.4370.61 | installed |
| Node / npm | 20.20.2 / 10.8.2 | installed |

## Planned commands

```sh
npm install
npm run tauri dev      # development window
npm run tauri build    # installer
```

## Rules

- The UI never touches the filesystem; it calls Rust commands.
- No analytics, no remote fonts, no third-party scripts.
- The window closes the server when it closes (no orphan listener).
