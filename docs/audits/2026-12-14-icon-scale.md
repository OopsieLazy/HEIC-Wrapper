# 2026-12-14 — taskbar icon scale

**Branch:** `fix/0009-icon-scale`
**Trigger:** the owner sent a taskbar screenshot. The green triangle filled the width of
its 32 px slot but only half the height, so it looked smaller than the icons beside it.

## What changed

| File | Change |
| --- | --- |
| `app/src-tauri/app-icon.svg` | Triangle group narrowed and stretched from 960x480 to 860x740 about the canvas centre. No background. |
| `app/src-tauri/icons/*` | Regenerated from the SVG with `npx tauri icon` |
| `docs/08-design.md` | Records the proportions and that a tile was rejected |

No Rust, JavaScript, config or dependency change.

## How it got here

Three builds, each photographed on the real taskbar.

1. **Stretch to 870x640, no tile.** Better, still light: a triangle covers about half the
   area of its bounding box, so it reads smaller than a round icon of the same slot.
2. **740x648 on a dark rounded tile** (`#121215`, `#26262b` hairline). Fills the slot, but
   the owner rejected it: the icon must stay a bare triangle with no background.
3. **Shipped: 860x740, no tile.** Close to square (ratio 1.16 instead of 2.0), so the
   triangle fills ~86% of the width and ~72% of the height of the slot while staying
   transparent.

## Verification

- `npx tauri icon app-icon.svg` regenerated every size; `icons/android` and `icons/ios`
  deleted afterwards, as before.
- 32 px PNG inspected zoomed 4x on a dark background: facets and edges survive.
- 128 px PNG inspected: proportions still read as folded paper, not a thin arrow.
- Release rebuild produced exe, MSI and NSIS setup; exe launched with a live window.
- Taskbar captured with `CopyFromScreen` after launch: larger triangle, no background.

## Findings

1. **`tauri icon` rejects `--` inside an SVG comment.** The abandoned tile attempt failed
   to parse because the comment said "--panel". Worth remembering for any future art.
2. **`tauri build` exits 1 after bundling on this machine even when everything is
   built.** Pre-existing, recorded in the 2026-12-13 audit; artifacts are correct.
3. **Icon cache.** Windows keeps the old taskbar icon for a process it still has running,
   so the rebuild stops the old process first.

## Not done

- No change to the phone page favicon or the in-app mark.
- No install/uninstall test of the rebuilt MSI and NSIS bundles.
