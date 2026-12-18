# ADR-0012 — Use the `drag` crate for native drag-out

- **Status:** Accepted (2026-12-17)
- **Deciders:** owner, agent
- **Implements:** [ADR-0009](0009-drag-out-required.md)

## Context

ADR-0009 requires dragging a converted row out of the results list onto the Desktop or
into a folder. A webview cannot start an operating-system file drag from HTML: the
browser drag-and-drop API can move text inside the page, but it cannot hand a real
`CF_HDROP` (Windows) or `text/uri-list` (Linux GTK) to Explorer, Files, or the Desktop.

The drag has to be native and must stay **copy-only**. Writing our own OLE
`IDataObject` / `IDropSource` COM objects on Windows and a GTK drag source on Linux means
hundreds of lines of platform `unsafe` code in the app shell, reviewed under the
security checklist.

## Decision

1. Add the `drag = "2.2"` crate directly (Apache-2.0 OR MIT, CrabNebula, active
   releases on crates.io, ~384k downloads as of 2026-12-15). It wraps OLE `DoDragDrop`
   with `CF_HDROP` on Windows and the GTK drag source on Linux. `drag` 2.2.0 was chosen
   because it uses the same `gtk` 0.19 line as Tauri 2.13, so Linux does not compile two
   GTK versions.
2. Expose one small Tauri command, `start_drag(window, paths)` in
   `app/src-tauri/src/dnd.rs`, instead of registering the plugin's frontend package. The
   page already has its own `invoke` calls, and this keeps the permission surface to one
   app command.
3. Validate every path in Rust before it reaches the OS: non-empty, at most 20 files,
   absolute, existing regular file, no quotes or control characters. The count cap keeps
   a buggy page from handing the shell a stat storm.
4. Drag in **copy** mode (`DragMode::Copy`) so a mistaken drop never removes the batch
   copy.
5. Start the drag from a pointer gesture in `app/src/main.js` after a 6 px movement
   threshold. Only final `ok` / `skipped` rows with a target path are draggable; error
   rows are not. A row drag starts a single file drag; dragging the whole batch is not
   offered.
6. Keep **S** (show in folder), **C** (copy path), **Open**, and the row click as
   always-present fallbacks. If the OS drag fails, the command returns an error and the
   page toasts it; nothing else changes.

## Consequences

**Good**

- Windows and Linux get a real OS drag with the same small call site.
- Validation lives in one Rust function with unit tests; the page cannot pass arbitrary
  paths or shell strings.
- Copy mode protects the batch folder.
- Removing the feature later is one command, one module, and one UI gesture.

**Bad**

- Adds one third-party crate and its transitive Windows 0.52 / GTK bindings. It is a
  supply-chain decision reviewed by `cargo audit` and the lockfile.
- On Windows `DoDragDrop` runs a modal loop on the UI thread, so the promise resolves
  only when the drag ends. That is normal for OLE drags and does not block conversion
  because no conversion is running while the user drags a result row.
- Linux drag needs a real session (X11 or a compositor with Wayland drag support) to
  verify; CI compiles it and its unit tests pass, but a real Linux drop is still a
  manual test item.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Hand-written OLE + GTK unsafe code | more unsafe surface than the app needs to own for one drag |
| `tauri-plugin-drag` + npm guest package | extra npm dependency and plugin permission layer; the underlying `drag` crate is enough and we call it from our own command |
| HTML5 drag / `DataTransfer` | cannot leave the webview as a real file drag |
| Move on drop | a bad drop would delete the only output copy (ADR-0009) |
| Drag every row at once | accidental mass copies; the requirement is drag the selected row |
| macOS support now | the app targets Windows and Linux; `drag` includes macOS if that changes, but it is untested here |
