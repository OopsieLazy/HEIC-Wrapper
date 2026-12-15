# fix: scale the app icon for the taskbar

**Branch:** `fix/0009-icon-scale` -> `main`
**Merge method:** squash (message: [0009-icon-scale.merge.txt](0009-icon-scale.merge.txt))
**Review round:** 1

## Summary

- One uniform `scale(1.05)` about the canvas centre in `app-icon.svg`.
- The original art is otherwise untouched: same path, same folds, transparent background.
- Regenerate every icon size from `app-icon.svg`.

## Why

At 32 px the triangle looked smaller than the icons beside it. The art spans 960 of 1024
canvas units, so a uniform 1.05 brings it to the full canvas width without changing its
proportions.

A non-uniform stretch and a dark background tile were both tried and rejected by the
owner, so neither is in this branch.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| Edge clipping at small sizes | 1.05 puts the widest points near the canvas edge | A corner loses its antialiasing at 32 px | 32 px inspection |
| Wrong sizes shipped | Regenerated `icons/*` | Blurry icon at one size | Inspected 32 and 128 px |
| Stale icon in build | `build.rs` rerun rule on `icons/icon.ico` | Old icon embedded | Icon extracted from the release exe |

## Testing

- [x] `npx tauri icon src-tauri/app-icon.svg` regenerated ICO, ICNS, PNG and Store sizes.
- [x] 32 px PNG inspected zoomed 8x on a dark background; 128 px inspected.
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
