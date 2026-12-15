# ADR-0006 — Drag-out is a spike; reveal/open ships first

- **Status:** Superseded in part by [ADR-0009](0009-drag-out-required.md) (2026-12-10)
- **Deciders:** owner, agent

## Context

The owner wants to "drag the entire converted file somewhere" from the results list.
A web page cannot start an operating-system file drag; only a native app can. Tauri is
native, so it is possible — but the implementation is platform-specific and easy to get
subtly wrong.

## Decision

1. Ship **guaranteed** actions first: **Show in folder**, **Open folder**, **Copy path**.
2. Run a time-boxed **spike** for true drag-out:
   - Windows: OLE `DoDragDrop` with `CF_HDROP` (via the `drag` crate or a small `windows`
     binding).
   - Linux: GTK drag source (XDND on X11; Wayland data device where available).
3. Ship drag-out only if the spike works on **both** Windows and Linux without
   regressions. Otherwise keep it behind a setting or drop it.

## Consequences

**Good**

- The core promise (find your files) is never blocked by drag-and-drop complexity.
- Drag-out is additive, testable, and removable.
- No false promise to the owner.

**Bad**

- Drag-out may never ship on one platform.
- Two code paths to maintain if it does.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Promise drag-out in v1 | unverifiable until spiked; high chance of a broken promise |
| Browser HTML5 drag only | cannot leave the window; not what the owner asked for |
| Clipboard copy of files | works, but not a drag; kept as a fallback action |
