# 02 — Roadmap

Each phase is a **vertical slice**: something the owner can actually run and judge.
No phase is "90% done" — it either meets its exit criteria or it is not done.

## Phase table

| Phase | Deliverable | Exit criteria | Status |
| --- | --- | --- | --- |
| **0** | Docs, ADRs, repo scaffold, legacy archive | Docs reviewed; git repo initialised; commands printed | ✅ 2026-12-10 |
| **1** | `core/` conversion library + CLI | Corpus converts; tests green; decoder chosen by evidence | ✅ 2026-12-10 |
| **2** | Native desktop UI | Drag folder → progress → results list; drag-out + reveal work | 🟨 shell built 2026-12-12; drag-out open |
| **3** | Phone upload over LAN | QR → phone upload → files on PC | 🟨 built 2026-12-12; real-phone test open |
| **4** | Optional Cloudflare Tunnel | Tunnel toggle + PIN + limits; documented risks | ⬜ |
| **5** | Packaging + Linux | Windows installer, Linux AppImage; both launch < 1 s | ⬜ |
| **6** | Hardening audit | Security + performance review signed off | ⬜ |

## Process (done 2026-12-11)

The project runs GitHub Flow: `type/NNNN-slug` branches, Conventional Commits,
squash merges, a PR template, CI on Ubuntu and Windows, a PR-title lint, and a
guardrail label for process files (ADR-0010). One record per PR lives in `docs/pr/`.

## Phase 1 — Core converter (the real first step)

Why first: the converter is the product. If it is wrong, a pretty UI just hides it.
It is also testable headlessly against the 316 real photos already on disk (684 MB).

Build:

- `core/` crate with `convert_one` / `convert_batch`.
- A tiny CLI: `heic-drop <input> --out <dir> --format jpeg --quality 95`.
- Decode with `heifer`; the `heic-rs` bake-off was skipped because the primary decoder
  passed the real corpus (recorded in ADR-0002).
- Metadata: EXIF, ICC, orientation → 1, source mtime copied.
- Atomic writes, skip-existing, collision suffixes, subfolder mirroring.
- Errors per file, never abort the batch.

Exit criteria:

- [x] 100% of *readable* corpus files convert; failures are named, not silent.
      **316/316, 0 failed.**
- [x] Output opens upright; every output's EXIF orientation reads back as 1.
      (Programmatic check. Visual check in Explorer/Photos is still a Phase 2 acceptance
      step, because this machine's thumbnail cache is not a test.)
- [x] EXIF date/camera/GPS and ICC profile present in output. **316/316 JPEGs had EXIF and
      ICC; 3/3 WebP and PNG had both.**
- [x] 316 photos < 2 min on this machine. **121.0 s final run, 4 workers, 383 ms/file**
      (an earlier run took 112.8 s; both are inside budget).
- [ ] `cargo test` covers: rotation, 10-bit, grid/tiled HEIC, corrupt file, uppercase
      extension, duplicate names, subfolders. **Covered:** orientation rewrite (unit),
      corrupt file, uppercase extension, duplicate names, subfolders, videos, size cap.
      **Not covered yet:** real 10-bit/HDR, real tiled/grid HEIC, real rotated HEIC —
      the corpus has none. Tracked as Phase 1 gaps in the audit.

### Phase 1 result (2026-12-10)

| Item | Result |
| --- | --- |
| Corpus | 316 HEIC, 683.9 MB, 0 failures |
| Wall time | 121.0 s final run (112.8 s earlier), 4 workers |
| Per file | 383 ms average, budget 400 ms |
| Peak working set | 412.5 MB on a 40-file sample, budget 500 MB |
| JPEG output | 1,476.3 MB total, q95 4:4:4 |
| Metadata | EXIF + ICC + orientation 1 on all 316 |
| WebP | lossless, 3/3 sample with EXIF/ICC (ADR-0008) |
| PNG | lossless RGB, 3/3 sample with EXIF/ICC |
| Bad file | 1 corrupt file failed alone; batch continued |
| Oversized file | 70 MB file rejected before read |

## Phase 2 — Desktop UI

- Tauri window: drop zone, format picker (per batch), quality, overwrite toggle.
- Live progress and a **scrollable result list** with per-file status.
- **Drag a row out** onto the Desktop or into a folder; the drop copies the file there
  (ADR-0009). Dragging the whole batch at once is not allowed; drag the selection.
- "Show in folder", "Open folder", "Copy path" — always present as fallbacks.
- Drag-out must be tested on Windows **and** Linux before this phase closes. If a platform
  cannot support it, the limitation is documented and the fallbacks still work.
- Remember last format and the window size.
- Opens as a **300 × 210** borderless widget in any corner of any connected display.
  Format, Quality, Save to, Display, Corner, and Settings live in a native title-bar
  right-click menu; Display and Corner move the window immediately and the choice is
  remembered.
- Shell status (2026-12-12): the native menu, format/quality choice, progress, list,
  reveal/copy/open fallbacks, and per-display/per-corner placement work on Windows.
  Drag-out is not in the build yet. Design record: [08-design.md](08-design.md).

Exit: owner drops a real folder, gets correct images, and can find them in one click.

## Phase 3 — Phone upload

Built 2026-12-12:

- Start/stop receiver from the title-bar menu or the `Phone` button; LAN IP detection;
  SVG QR code.
- Plain HTML + ES5 phone page: pick photos, upload one XHR per file, per-file result.
- Friendly LAN address `http://nottco.local/` via mDNS, port 80 preferred, 8080 and an
  ephemeral port as fallbacks; IP fallback shown in the sheet (ADR-0011).
- Open LAN uploads with no token, made safe by an upload-only server and run caps;
  auto-convert after the last upload.
- Upload limits: HEIC/HEIF only, real `ftyp`/brand check, 64 MB per file, 96 MB per
  request, 20 files per request, 200 files / 2 GB per run; names sanitised and unique.
- Temp upload folder under `%TEMP%\dropstation-uploads\<run>\`; files then convert to
  the normal timestamped batch. The current run is removed on a clean exit, and folders
  older than 24 hours are swept on the next start.
- Idle auto-stop after ten minutes without a request; the listener and the mDNS name are
  withdrawn and the page turns the **Phone** button off.
- Green half-diamond app icon: the lower half of the diamond is a rounded downward
  triangle folded into origami facets with crease lines; no lettering or separate arrow.

Still open:

- Real iPhone **and** Android hardware tests: the owner confirmed a real-phone upload
  works (2026-12-14); the second platform and Android <12 `.local` fallback are not
  separately recorded. Safari may transcode HEIC→JPEG, which the server rejects today.
- ~~A clear firewall hint before the first `0.0.0.0` bind.~~ Done: on Windows the phone
  sheet says "If the phone cannot connect, allow Drop Station in Windows Firewall."
- ~~A CSP header on the served phone page (the desktop page also still has no CSP).~~
  Done: strict CSP and security headers on the phone server, CSP in `tauri.conf.json`.

Exit (unchanged): iPhone and Android both upload 10+ photos to a new timestamped batch.

## Phase 4 — Optional tunnel

- Detect `cloudflared`; show a copy-paste command; never auto-run.
- Force a PIN when tunnel mode is on, since the LAN listener is open by design.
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
| Lossy WebP needs a C encoder (`libwebp`) | high | v1 ships lossless WebP; JPEG remains default (ADR-0008) |
| Native drag-out is platform-specific and flaky | high | required by ADR-0009; reveal/open/copy remain fallbacks; test both OSes |
| Phone browser blocks plain HTTP features | low | file input works over HTTP; add HTTPS only if a feature needs it |
| Firewall blocks the port | medium | detect + show the exact rule; try next port |
| Windows SmartScreen warns on unsigned installer | high | document it; code-signing is a later, paid step |
| Scope creep ("just add editing") | medium | non-goals in `00-overview.md`; new ideas need an ADR |

## What "done" looks like for v1

A non-technical user can: open the app, drop a folder, pick JPEG, and find correct
images on the Desktop — or scan a QR code and send photos from the phone — without
reading any documentation.
