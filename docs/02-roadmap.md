# 02 — Roadmap

Each phase is a **vertical slice**: something the owner can actually run and judge.
No phase is "90% done" — it either meets its exit criteria or it is not done.

## Phase table

| Phase | Deliverable | Exit criteria | Status |
| --- | --- | --- | --- |
| **0** | Docs, ADRs, repo scaffold, legacy archive | Docs reviewed; git repo initialised; commands printed | ✅ 2026-12-10 |
| **1** | `core/` conversion library + CLI | Corpus converts; tests green; decoder chosen by evidence | ⬜ next |
| **2** | Native desktop UI | Drag folder → progress → results; reveal in folder works | ⬜ |
| **3** | Phone upload over LAN | QR → phone upload → files on PC | ⬜ |
| **4** | Optional Cloudflare Tunnel | Tunnel toggle + PIN + limits; documented risks | ⬜ |
| **5** | Packaging + Linux | Windows installer, Linux AppImage; both launch < 1 s | ⬜ |
| **6** | Hardening audit | Security + performance review signed off | ⬜ |

## Phase 1 — Core converter (the real first step)

Why first: the converter is the product. If it is wrong, a pretty UI just hides it.
It is also testable headlessly against the 316 real photos already on disk (684 MB).

Build:

- `core/` crate with a `convert_file` / `convert_batch` API.
- A tiny CLI: `heicdrop-core <input> --out <dir> --format jpeg --quality 95`.
- Decode with `heifer`; measure against `heic-rs` on the corpus; record the winner.
- Metadata: EXIF, ICC, orientation → 1, source mtime copied.
- Atomic writes, skip-existing, collision suffixes, subfolder mirroring.
- Errors per file, never abort the batch.

Exit criteria:

- [ ] 100% of *readable* corpus files convert; failures are named, not silent.
- [ ] Output opens upright in Explorer, Photos, and a browser.
- [ ] EXIF date/camera/GPS and ICC profile present in output.
- [ ] 316 photos < 2 min on this machine.
- [ ] `cargo test` covers: rotation, 10-bit, grid/tiled HEIC, corrupt file, uppercase
      extension, duplicate names, subfolders.

## Phase 2 — Desktop UI

- Tauri window: drop zone, format picker (per batch), quality, overwrite toggle.
- Live progress and a result list with per-file status.
- "Show in folder", "Open folder", "Copy path" — guaranteed actions.
- Native drag-out spike; ship it only if it works on Windows **and** Linux.
- Remember last format and window size.

Exit: owner drops a real folder, gets correct images, and can find them in one click.

## Phase 3 — Phone upload

- Start/stop receiver; LAN IP detection; QR code.
- Mobile page: pick photos, choose format, upload, see per-file result.
- Token in the URL, per-session, rotated; upload size and pixel limits.
- Auto-stop after idle; clear firewall hint on first run.

Exit: iPhone and Android both upload 10+ photos to a new timestamped batch.

## Phase 4 — Optional tunnel

- Detect `cloudflared`; show a copy-paste command; never auto-run.
- Force PIN + rotate token when tunnel mode is on.
- Document Cloudflare's ~100 MB request cap and privacy implications.

Exit: upload works from outside the LAN, and turning it off restores LAN-only.

## Phase 5 — Packaging

- Windows: NSIS or MSI, per-user install, no admin prompt if possible.
- Linux: AppImage, plus `.deb` if cheap.
- Icons, version string, About panel.
- Measure cold start and installer size against the goals.

## Phase 6 — Audit

- Senior-engineer review of code, security, performance, UX.
- Fix or file every finding; write `docs/audits/`.

## Risks

| Risk | Likelihood | Mitigation |
| --- | --- | --- |
| Pure-Rust decoder fails on some iPhone files | medium | corpus test in Phase 1; `libheif` fallback behind a feature flag |
| Lossy WebP needs a C encoder (`libwebp`) | medium | default stays JPEG; ship lossless WebP or accept one small C dep (ADR-0005) |
| Native drag-out is platform-specific and flaky | high | ship reveal/open first; drag-out is additive |
| Phone browser blocks plain HTTP features | low | file input works over HTTP; add HTTPS only if a feature needs it |
| Firewall blocks the port | medium | detect + show the exact rule; try next port |
| Windows SmartScreen warns on unsigned installer | high | document it; code-signing is a later, paid step |
| Scope creep ("just add editing") | medium | non-goals in `00-overview.md`; new ideas need an ADR |

## What "done" looks like for v1

A non-technical user can: open the app, drop a folder, pick JPEG, and find correct
images on the Desktop — or scan a QR code and send photos from the phone — without
reading any documentation.
