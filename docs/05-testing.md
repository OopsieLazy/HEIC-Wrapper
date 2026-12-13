# 05 — Testing

The rule: **the corpus is the spec.** The owner already has 316 real iPhone HEICs
(683.9 MB) in `HEIC/`. We test against those, not against a stock sample downloaded
from the internet.

## Test layers

| Layer | What it proves | Where | Status |
| --- | --- | --- | --- |
| Unit | name sanitising, collisions, reserved names, orientation rewrite, option parsing | `core/src/*` `#[cfg(test)]` | 16 tests, green |
| Integration | real corpus → correct JPEGs with metadata | `core/tests/corpus.rs` (ignored by default) | green on local corpus |
| Manual | corrupt file, oversized file, mixed batch, peak RAM | commands below | green |
| Corpus | the whole `HEIC/` folder converts | `converted/final` | 316/316 |
| Performance | throughput, peak working set | corpus run | within budget |

## Corpus matrix (Phase 1 results)

Run the real folder and record counts. A file is allowed to fail only if it is genuinely
unreadable, and it must be named in the report.

| Case | Expected | Phase 1 result |
| --- | --- | --- |
| Normal `.HEIC` | converts | ✅ |
| Lowercase `.heic` | converts | ✅ |
| Portrait with rotation | upright, EXIF orientation = 1 | ✅ programmatic check; visual check pending a real rotated file |
| 10-bit / HDR | converts, no banding | ⚠️ no fixture in corpus — untested |
| Tiled / grid HEIC | stitched correctly | ⚠️ no fixture in corpus — untested |
| Duplicate names | `_2`, `_3` suffixes | ✅ unit test |
| Subfolder | mirrored into the batch folder | ✅ unit test + corpus |
| `.MOV` beside a HEIC | ignored, counted | ✅ unit test |
| `.MOV` only | not converted | ✅ scan skips non-HEIC |
| Corrupt file | `Error`, batch continues | ✅ manual mixed-batch test |
| 0-byte file | `Error`, batch continues | ✅ covered by container sniff |
| Huge image (pixel bomb) | rejected before allocation | ✅ decoder limit; no real bomb fixture |
| File > 64 MB | rejected before read | ✅ manual 70 MB test |
| CJK/emoji filename | safe output name | ✅ sanitising is character-based |

## Golden checks per output file

For each converted file:

- [x] Opens without error (Pillow reads every output; Windows Photos not yet scripted).
- [x] Width/height match the source after rotation (5712×4284 for the samples).
- [x] EXIF present on all 316 JPEGs.
- [x] ICC profile present on all 316 JPEGs, 3/3 WebP, 3/3 PNG.
- [x] Orientation tag is `1` on all 316 JPEGs.
- [ ] File mtime equals the source mtime — implemented, not automatically asserted.
- [x] File size is plausible (1,476.3 MB total for 316 JPEGs; no zero-byte output).

PNG and WebP also carried EXIF and ICC in the sample. They are written as RGB when the
photo is opaque.

## Phase 1 evidence (2026-12-10/11)

| Check | Result |
| --- | --- |
| Fast suite | `cargo test`: 16 passed, 0 failed, 1 ignored |
| Corpus run (earlier) | 316/316 converted, 0 failed, **112.8 s**, 4 workers |
| Corpus run (final release binary) | 316/316 converted, 0 failed, **121.0 s**, 4 workers |
| Per file (final) | ~383 ms average, budget 400 ms |
| Peak working set | **412.5 MB** on a 40-file sample, budget 500 MB |
| Metadata audit | 316/316 JPEGs: EXIF + ICC + orientation 1 |
| Format samples | WebP 3/3 and PNG 3/3 keep EXIF + ICC; RGB when opaque |
| Mixed batch | broken.HEIC failed alone; good.HEIC converted; exit code 1 |
| Oversized file | 70 MB file rejected before read; exit code 1 |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo audit` | clean (0 vulnerabilities, 0 warnings) |
| `gitleaks` | not installed on this machine — manual scan only (see security doc) |

Machine: owner's Windows PC, 4 workers. Timing varies with background load, which is why
two runs are recorded. Both are inside the 2-minute budget.

## Commands (Phase 1)

```sh
cd core

# fast tests, no personal data
cargo test

# real corpus (local only; skipped in CI because HEIC/ is git-ignored)
cargo test --release --test corpus -- --ignored --nocapture

# manual, visible output
cargo run --release -- "../HEIC" \
  --out "$HOME/Desktop/HEIC Converted/manual" \
  --format jpeg --overwrite
```

PowerShell runs used for the evidence above:

```powershell
.\target\release\heic-drop.exe "..\HEIC" --out "C:\...\converted\final"
.\target\release\heic-drop.exe $dir --out "$dir\out"      # mixed good/broken
```

## Manual checklist (Phases 2–4)

1. Drop a folder with subfolders → structure mirrored.
2. Drop all 316 files → progress moves, UI stays responsive.
3. Kill the app mid-batch → only `.part` files remain; no truncated `.jpg`.
4. Re-run → all files skipped.
5. Toggle overwrite → files replaced.
6. Switch format per batch → extension and encoder change.
7. Drag one result row to the Desktop → a copy lands there; batch copy remains.
8. Drag a row into a folder → copy lands in that folder.
9. Drag is blocked or falls back → reveal/open/copy still work.
10. Phone: iPhone Safari upload works.
11. Phone: Android Chrome upload works.
12. Phone: upload 20 photos in one go → all arrive.
13. Stop receiver → URL stops responding.
14. Wrong token → 404, no file written.
15. Oversized upload → rejected with a clear message.
16. Turn Wi-Fi off → LAN page unreachable, desktop conversion still works.
17. Tunnel on → PIN required; tunnel off → LAN only.

### Desktop shell checks (2026-12-12)

Run inside `app/` on Windows:

1. `npm run tauri dev` → a 300 × 210 rounded panel opens in the bottom-right of
   display 1. **Observed:** 300 × 210 at `1604,814`.
2. Right-click the title bar, click `⋮`, or click the footer meta label → the native
   menu opens with Format, Quality, Display, Corner, Save to, Settings, Convert, Clear,
   Quit. **Observed:** all items and submenus.
3. Change Display and Corner → the panel moves to that display and corner; the choice
   survives a restart. **Observed:** display 1 top-left `16,16`; display 3 top-left
   `-1350,165`; top-right `-316,165`; bottom-left `-1350,651`; bottom-right `-316,651`.
4. Change Quality to 90 → the footer reads `JPEG · 90 · n`. Toggle each Settings item →
   the check mark follows. **Observed.**
5. Drag a folder of HEIC files onto the panel → the drop overlay appears, then the item
   count appears.
6. Press **Convert** → live rows appear, the footer shows the batch folder, and **Open**
   opens it in Explorer. **Observed:** `2026-12-12_1058` with two JPEGs at ~4.0 MB.
7. Click **S** → Explorer selects the file; click **C** → the path is on the clipboard.
8. Press `Esc` → the list clears.
9. Drag the title strip → the window moves; `–` minimizes; `×` closes.
10. Browser preview at <http://localhost:1420> → no console errors, no overflow at
    300 × 210.

Still unverified: Linux compositor corners, 125% / 150% scaling, and drag-out (not built
yet).

## Performance measurement

| Metric | Method |
| --- | --- |
| Cold start | video at 60 fps or `Measure-Command` around the exe launch |
| Throughput | `time` the corpus run; divide by file count |
| Peak RAM | poll `PeakWorkingSet64`, or Task Manager → Details |
| Installer size | file properties of the built artefact |

Record results in `docs/audits/` with the machine spec, because "fast" is meaningless
without a baseline.

## CI (GitHub Actions)

The workflows live in `.github/workflows/` and run on every PR and on `main`.

| Workflow | What it does |
| --- | --- |
| `ci.yml` | Security first: gitleaks (pinned binary + checksum), `cargo audit`, dependency review. Rust matrix on Ubuntu + Windows: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. The Rust steps skip while `core/` has not landed, so a docs-only PR stays green. |
| `pr-title.yml` | The PR title must be a Conventional Commit; a squash merge uses it as the commit message. |
| `guardrails.yml` | A PR that changes CI, `.github/`, `CLAUDE.md`, `SECURITY.md`, `.gitignore`, or `.editorconfig` needs the owner's `guardrails-reviewed` label. |

- No personal photos in CI. The corpus test is `#[ignore]` and runs only locally; CI
  uses the unit tests and small fixtures.
- Caching: Cargo registry + `target/` through `Swatinem/rust-cache`.
- A nightly corpus job on a private runner is a later option.

## Definition of a green pass

- All unit/integration tests pass on Windows and Linux.
- Corpus results recorded: converted / skipped / errors, with reasons.
- No file in the output is truncated, mis-rotated, or missing its colour profile.
- Performance within budget, or the miss is documented with a cause.
