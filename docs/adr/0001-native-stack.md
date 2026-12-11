# ADR-0001 — Native stack: Tauri 2 + Rust

- **Status:** Accepted (2026-12-10)
- **Deciders:** owner, agent

## Context

The owner wants a small, fast-launching, native utility for Windows and Linux. It must
convert HEIC, watch a folder, and later run a small local server. "Native" and "fast"
rule out shipping a browser engine. The machine already has Rust 1.96, MSVC Build
Tools, Node 20, and WebView2 158.

## Decision

Use **Tauri 2** with a **Rust core** and a thin HTML/TypeScript UI rendered by the
operating system's webview (WebView2 on Windows, WebKitGTK on Linux).

## Consequences

**Good**

- Installer around 8–10 MB; cold start well under a second.
- One Rust codebase for both operating systems.
- Real native capabilities: file dialogs, tray, OS drag-and-drop, filesystem access.
- The webview is only the UI; all logic is testable Rust.

**Bad**

- Linux needs WebKitGTK dev packages to build and a compatible runtime to run.
- Native drag-out still needs per-platform glue (see ADR-0006).
- Webview differences can cause small UI inconsistencies.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Electron | ~120 MB, ships Chromium, slow start — the opposite of the brief |
| Python + PySide | runtime/packaging fragility, slow start, large bundles |
| .NET + Avalonia | good, but ~60 MB self-contained and a second language for no gain |
| Go + Wails | viable, but weaker native drag-and-drop and a smaller desktop ecosystem |
