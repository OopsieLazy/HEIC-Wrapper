# fix: scale the app icon for the taskbar

**Branch:** `fix/0009-icon-scale` -> `main`
**Merge method:** squash (message: [0009-icon-scale.merge.txt](0009-icon-scale.merge.txt))
**Review round:** 1

## Summary

- Stretch the origami triangle from 960x480 to 860x740 about the canvas centre, so it is
  close to square instead of two-to-one.
- Keep the background transparent: no tile, no plate.
- Regenerate every icon size from `app-icon.svg`.

## Why

The owner's taskbar screenshot showed the green triangle smaller than the icons beside
it: wide, flat art on a square canvas fills the width and half the height. Narrowing and
stretching the art is the fix that keeps the bare-triangle identity.

A dark rounded tile was tried between these two and rejected by the owner, so it is not
in this branch.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| Triangle looks thin or stretched | Proportions in `app-icon.svg` | Icon reads as an arrow rather than folded paper | 32 and 128 px inspection |
| Wrong sizes shipped | Regenerated `icons/*` | Blurry icon at one size | Inspected 32 and 128 px |
| Stale icon in build | `build.rs` rerun rule on `icons/icon.ico` | Old icon embedded | Icon extracted from the release exe |

## Testing

- [x] `npx tauri icon src-tauri/app-icon.svg` regenerated ICO, ICNS, PNG and Store sizes.
- [x] 32 px PNG inspected zoomed 4x on a dark background; 128 px inspected.
- [x] Release exe, MSI and NSIS rebuilt; exe launched with a live window handle.
- [x] Taskbar screenshot captured and compared against neighbouring icons.
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (icon scale)
Secrets:      image assets and docs only; no secret data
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
