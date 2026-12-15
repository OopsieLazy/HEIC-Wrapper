# 00 — Overview

## The problem, in one paragraph

An iPhone saves photos as **HEIC**. Many websites, upload forms and older programs do
not accept HEIC. The owner wants the photos on the PC as normal images (JPEG/WebP/PNG),
quickly, without sending personal photos through someone else's cloud. Sometimes the
photos are already on the PC; sometimes they are still on the phone.

## What we are building

**Drop Station** — one small native app that does two jobs:

1. **Desktop:** drag a folder (or files) of HEIC photos in, pick an output format, get
   converted images in a folder on the Desktop.
2. **Phone:** while the app is open, scan a QR code or type `nottco.local` on the phone,
   pick photos in the phone browser, and they are converted on the PC and saved to the
   same output folder.

## Who it is for

One person: the owner. It is a personal tool, not a SaaS product. That lets us choose
simple over multi-tenant.

## Goals

| Goal | Target | Why |
| --- | --- | --- |
| Fast launch | cold start **< 1 s** | it is a utility, not an app you wait for |
| Small install | **< 15 MB** Windows installer | no Electron-sized download |
| Native | Windows + Linux, one codebase | owner uses both |
| Correct images | upright, EXIF + ICC kept, no colour shift | images go on a website |
| Private | no third-party upload | personal photos |
| Predictable output | `Desktop\HEIC Converted\<timestamp>\` | easy to find, outside the repo |
| Batch proof | 316 photos in **< 2 min** | measured corpus: 316 files, 684 MB |

## Non-goals (explicitly out of scope)

- A public website or hosted service.
- A native iOS/Android app. The phone uses a one-page local upload form.
- Cloud storage, accounts, sharing links, social features.
- Editing photos (crop, filters, resize beyond optional presets).
- Video conversion. Live Photo `.MOV` clips are ignored, not converted.
- Supporting every camera format. HEIC/HEIF in, common web formats out.

## Hard constraints

- **GitHub Pages is static.** It cannot run the converter or receive uploads. It is not
  in the runtime path. (See ADR-0003.)
- **No web app.** The desktop product is native. The phone page is a small local
  transfer surface served by the desktop app, not a hosted product.
- **No secrets or personal photos in git.** Enforced by `.gitignore` and the audit.
- **Owner drives git.** The agent never commits or pushes.

## Success tests (how we know it is done)

1. Drop the real `HEIC/` corpus on the app → all readable photos convert, none corrupt
   the batch, output is upright and colour-correct.
2. Open the app on a phone on the same Wi-Fi → QR scan → upload 10 photos → they appear
   on the PC in a new timestamped folder.
3. Kill the app mid-batch → no half-written files remain (atomic writes).
4. Re-run the same batch → existing files are skipped, not duplicated.
5. Cold start measured under 1 second on the owner's machine.
6. Unplug the internet → desktop conversion and LAN upload still work.

## Current status (2026-12-13)

- Phase 0 complete: docs, decisions, repo scaffold, legacy Python archived.
- **Phase 1 complete:** GUI-free `core/` crate + CLI; 316/316 real photos converted;
  EXIF, ICC and orientation verified; tests, clippy and `cargo audit` clean.
- **Phase 2 built:** the 300 × 210 desktop widget, native menu, conversion, list and
  reveal/open/copy. Native drag-out is still open (ADR-0009).
- **Phase 3 built:** `nottco.local` phone upload, upload-only server with caps, ten-minute
  idle stop, temp cleanup, and a Windows release bundle. A real-phone test is still open.

## Open items

| Item | Owner decision needed? | Default if silent |
| --- | --- | --- |
| App licence | yes — **MIT chosen** | `LICENSE` present, copyright "znott" |
| Exact timestamp format | no | `YYYY-MM-DD_HHMM` local time |
| Overwrite existing files | no | skip, with an "overwrite" toggle |
| WebP quality | no | lossless in v1 (ADR-0008) |
| Tunnel hostname | later | none; LAN only until asked |
