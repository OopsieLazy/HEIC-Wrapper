# fix: scale the app icon for the taskbar

**Branch:** `fix/0009-icon-scale` -> `main`
**Merge method:** squash (message: [0009-icon-scale.merge.txt](0009-icon-scale.merge.txt))
**Review round:** 1

## Summary

- Stretch the origami triangle from 960x480 to 740x648 about the canvas centre.
- Put it on a dark rounded tile so it fills a square taskbar slot.
- Regenerate every icon size from `app-icon.svg`.

## Why

The owner's taskbar screenshot showed the green triangle smaller than the icons beside
it: wide and flat art on a transparent square canvas fills the width and half the
height. A plate is what makes it read at 32 px; the stretch alone was not enough.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| Icon looks different on other surfaces | New tile and proportions in `app-icon.svg` | Title bar, shortcut or installer icon looks off-brand | 32/128 px inspection; exe icon extraction |
| Wrong sizes shipped | Regenerated `icons/*` | Blurry icon at one size | Inspected 32 and 128 px |
| Stale icon in build | `build.rs` rerun rule on `icons/icon.ico` | Old icon embedded | Extracted icon from the release exe |

## Testing

- [x] `npx tauri icon src-tauri/app-icon.svg` regenerated ICO, ICNS, PNG and Store sizes.
- [x] 32 px and 128 px PNGs inspected: triangle legible, tile fills the slot.
- [x] Release exe, MSI and NSIS rebuilt; exe launched with a live window handle.
- [x] Taskbar screenshot captured and compared against neighbouring icons.
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (icon scale)
Secrets:      no new files beyond image assets; no secret data
Dependencies: none added; no manifest change
Injection:    no code change
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry, no network change
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none (images and docs only).

## Risk and rollback

- Risk: **low** - artwork and generated assets only.
- Data impact: none.
- Rollback: revert the squash commit; the previous SVG and icons return.
