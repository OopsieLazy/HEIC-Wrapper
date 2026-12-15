# 2026-12-14 — taskbar icon scale

**Branch:** `fix/0009-icon-scale`
**Trigger:** the owner sent a taskbar screenshot. The green triangle filled the width of
its 32 px slot but only half the height, so it looked smaller than the icons beside it.

## What changed

| File | Change |
| --- | --- |
| `app/src-tauri/app-icon.svg` | Triangle group narrowed and stretched (960x480 -> 740x648 about the canvas centre) and placed on a dark rounded tile |
| `app/src-tauri/icons/*` | Regenerated from the SVG with `npx tauri icon` |
| `docs/08-design.md` | Records the reason the tile exists |

No Rust, JavaScript, config or dependency change.

## Why the first attempt was not enough

Attempt 1 kept the bare triangle and stretched it to 870x640. Rebuilt, launched and
captured the taskbar: still visibly lighter than the neighbours. A triangle covers about
half the area of its bounding box, so padding cannot fix it; it needs a plate.

Attempt 2 (shipped) is a triangle of 740x648 inside a 940x940 rounded tile. At 32 px the
tile now fills the slot like a round icon and the triangle stays legible as a "V".

## Verification

- `npx tauri icon app-icon.svg` regenerated every size; `icons/android` and `icons/ios`
  deleted afterwards, as before.
- Release rebuild produced exe, MSI and NSIS setup.
- Released exe launched (window handle present), taskbar captured with
  `CopyFromScreen`, cropped and zoomed 4x: dark tile, readable green triangle.
- 32 px and 128 px PNGs inspected directly.

## Findings

1. **`tauri icon` rejects `--` inside an SVG comment.** The first tile attempt failed to
   parse because the comment said "--panel". Removed the double hyphen; no other change.
2. **`tauri build` exits 1 after bundling on this machine even when everything is
   built.** Pre-existing, recorded in the 2026-12-13 audit; artifacts are correct.
3. **Icon cache.** Windows may keep showing the old taskbar icon for a launched process
   until the old binary's process exits; the rebuild stops it first for that reason.

## Not done

- No change to the phone page favicon or `index.html` mark; both inherit the new SVG only
  where they reference the icon files.
- No install/uninstall test of the rebuilt MSI and NSIS bundles.
