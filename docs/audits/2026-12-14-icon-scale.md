# 2026-12-14 — taskbar icon scale

**Branch:** `fix/0009-icon-scale`
**Trigger:** the owner sent a taskbar screenshot. The green triangle looked smaller than
the icons beside it.

## What changed

| File | Change |
| --- | --- |
| `app/src-tauri/app-icon.svg` | One uniform `scale(1.05)` about the canvas centre. The art is otherwise untouched: same path, same folds, transparent background. |
| `app/src-tauri/icons/*` | Regenerated from the SVG with `npx tauri icon` |
| `docs/08-design.md` | Records the scale and the two rejected attempts |

No Rust, JavaScript, config or dependency change.

## How it got here

Four builds, each photographed on the real taskbar.

1. **Uniform stretch to 870x640, no tile.** Rejected: the folds looked thin.
2. **740x648 on a dark rounded tile.** Rejected: the owner wants no background.
3. **860x740, no tile.** Rejected: still distorted.
4. **Shipped: original art, uniform 1.05.** Nothing is distorted; the drawing simply
   reaches the full canvas width (960 -> 1008 of 1024).

## The arithmetic that bounds this

The art is 960 x 480 on a 1024 canvas: two-to-one. Uniform scaling can therefore only
add about 6% before the width clips, and the height will still be roughly half the slot.
Filling a square slot completely requires either a distortion (rejected) or a plate
behind the triangle (rejected). This is the honest maximum for the current shape.

## Verification

- `npx tauri icon app-icon.svg` regenerated every size; `icons/android` and `icons/ios`
  deleted afterwards, as before.
- 32 px PNG inspected zoomed 8x on a dark background; 128 px inspected.
- Release rebuild produced exe, MSI and NSIS setup; exe launched with a live window.
- Taskbar captured with `CopyFromScreen` after launch.

## Findings

1. **`tauri icon` rejects `--` inside an SVG comment.** A rejected attempt failed to parse
   for that reason alone. Worth remembering.
2. **`tauri build` exits 1 after bundling on this machine even when everything is
   built.** Pre-existing, recorded in the 2026-12-13 audit; artifacts are correct.
3. **Icon cache.** Windows keeps the old taskbar icon for a process it still has running,
   so the rebuild stops the old process first.

## Not done

- No change to the phone page favicon or the in-app mark.
- No install/uninstall test of the rebuilt MSI and NSIS bundles.
