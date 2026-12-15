# ADR-0009 — Results list with drag-out is required

- **Status:** Accepted (2026-12-10)
- **Deciders:** owner
- **Supersedes in part:** [ADR-0006](0006-native-drag-out.md)

## Context

ADR-0006 treated drag-out as an optional spike and made "Show in folder" the guaranteed
action. The owner has now stated the desktop requirement directly:

> The computer version should have the folder in a list format with scroll bar, then drag
> from list onto desktop or into a folder (downloaded).

That makes the list and the drag a product requirement for Phase 2, not a bonus.

## Decision

1. Phase 2 shows converted files in a **scrollable list**, one row per file, with status.
2. A row can be **dragged out** of the window onto the Desktop or into a folder. The drop
   **copies** the file to that location. The original stays in the batch folder.
3. **Show in folder**, **Open folder**, and **Copy path** remain, always. They are the
   fallback for a platform or session where drag does not work, and for keyboard users.
4. Windows is implemented first with OLE `DoDragDrop` and `CF_HDROP`. Linux follows with
   the GTK drag source (XDND on X11, data device on Wayland).
5. Phase 2 is not "done" until drag-out is tested on Windows **and** Linux. If one
   platform genuinely cannot support it, that limitation is written in the docs and the
   fallback actions still work; it is not silently dropped.

## Consequences

**Good**

- Matches how the owner actually wants to move files: list on one side, Desktop/folder on
  the other.
- Copy-on-drop is safe: a mistaken drop never removes the batch copy.
- Fallback actions keep the app usable if a drag implementation breaks.

**Bad**

- Platform-specific unsafe/native code in the Tauri layer, reviewed under the security
  rules.
- Wayland drag has more edge cases than X11 and needs its own test.
- Dragging 300 rows at once must be bounded; the UI drags the selected row(s) only.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Reveal/open only (ADR-0006 shape) | owner explicitly asked for drag-out |
| Move instead of copy on drop | a bad drop would remove the only output copy |
| HTML5 drag inside the webview | cannot leave the window; not a real file drag |
| Drag every row at once | accidental mass copies; drag the selection, not the batch |
