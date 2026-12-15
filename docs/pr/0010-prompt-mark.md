# feat: use the triangle mark in the app prompt

**Branch:** `feat/0010-prompt-mark` -> `main`
**Merge method:** squash (message: [0010-prompt-mark.merge.txt](0010-prompt-mark.merge.txt))
**Review round:** 1

## Summary

- Replace the amber square above "Drop HEIC" with the folded half-diamond mark.
- Keep the square saved as `app/src-tauri/reference/amber-square-icon.svg`.

## Why

The owner wants the app's prompt mark to match the triangle icon. The square is retired,
not deleted, in case it is wanted back.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| Mark too small or misaligned | `.prompt-mark` sizing in `styles.css` | Prompt looks off-centre | Manual launch |
| Missing asset in the bundle | `index.html` img points to `src/assets/mark.svg` | Broken image in the built app | `vite build` output and manual launch |

## Testing

- [x] `npm run build` succeeds; the built HTML inlines the SVG.
- [x] Release exe launched and the window captured: triangle mark above "Drop HEIC".
- [ ] CI on this PR: pending.

## Security audit

```
Security audit - 2026-12-14 (prompt mark)
Secrets:      no secrets; static SVG asset only
Dependencies: none added
Injection:    no new script; static img with empty alt
Auth:         no server change
DoS:          no runtime change
Privacy:      no telemetry
Threat model: unchanged
Blocking findings: none
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** - static image and CSS only.
- Rollback: revert the squash commit.
