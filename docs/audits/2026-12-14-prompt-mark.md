# 2026-12-14 — prompt mark uses the triangle

**Branch:** `feat/0010-prompt-mark`
**Trigger:** the owner asked for the triangle icon to replace the amber square in the app
prompt, keeping the square saved as a reference.

## What changed

| File | Change |
| --- | --- |
| `app/index.html` | `.prompt-mark` is now an `<img>` pointing at `src/assets/mark.svg`, `alt=""` |
| `app/src/assets/mark.svg` | The folded half-diamond from `app-icon.svg`, viewBox cropped to the art |
| `app/src/styles.css` | `.prompt-mark` is 24 px wide, auto height, block; amber background and radius removed |
| `app/src-tauri/reference/amber-square-icon.svg` | Reference copy of the amber rounded square, unused by the build |
| `docs/08-design.md` | Records the prompt mark and the reference file |

No Rust, Tauri config, dependency or release-artifact change.

## Verification

- `npm run build` succeeded; the built `dist/index.html` inlines the SVG as a `data:` URI
  (smaller than Vite's inline limit), and the asset is present in the generated HTML.
- Release build produced exe, MSI and NSIS setup. The exe was launched and the 300 x 210
  window captured at 2x: the green folded triangle sits above "Drop HEIC", centred, with
  no amber square behind it.
- No JavaScript was added; the mark is decorative and static.

## Findings

- None. The change is three small frontend edits and one reference asset.
- The app icon and installers are untouched on this branch; the taskbar scale remains on
  PR #6 (`fix/0009-icon-scale`).

## Not done

- Installer install/uninstall was not re-tested for this frontend-only change.
