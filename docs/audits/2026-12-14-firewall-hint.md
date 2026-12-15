# 2026-12-14 — Windows Firewall hint in the phone sheet

**Branch:** `feat/0017-firewall-hint`
**Addresses:** audit M4 (`docs/audits/2026-12-14-full-build.md`).

## What changed

- `app/src/main.js`: `phoneHintText(info)` builds the sheet hint. On Windows it appends
  "If the phone cannot connect, allow Drop Station in Windows Firewall."; other
  platforms keep the previous hint.
- `docs/02-roadmap.md`, `docs/08-design.md`: record the hint and that it is not
  automatic detection.

## Verification

- `npm run build` passed.
- Release build launched; **Phone** clicked; sheet captured after the toast cleared:
  QR, URL, four-line hint including the Windows Firewall sentence, and both buttons fit
  inside the 300 x 210 window.
- Closed the app with `WM_CLOSE`; the upload folder was removed.

## Findings

1. **Existing toast overlap (not new):** for the first few seconds after clicking
   Phone, the "Phone upload ready" toast sits over the lower sheet area at
   `bottom: 44px`. It clears on its own; the hint and buttons are visible afterwards.
   A later UI pass could move the toast below the sheet or shorten its lifetime.
2. **Hint is always shown on Windows** rather than only after a failed connection.
   Detecting a blocked inbound port from the PC is unreliable, so the hint is the
   honest approach.

## Not done

- No button that opens `firewall.cpl`; no `netsh` rule changes (avoids elevation and
  silent firewall edits).
