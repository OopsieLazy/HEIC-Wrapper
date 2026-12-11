# 05 — Testing

The rule: **the corpus is the spec.** The owner already has 316 real iPhone HEICs
(684 MB) in
`HEIC/`. We test against those, not against a stock sample downloaded from the internet.

## Test layers

| Layer | What it proves | Where |
| --- | --- | --- |
| Unit | orientation math, name sanitising, collision suffixes | `core/src/*` `#[cfg(test)]` |
| Integration | one real HEIC → one correct JPEG | `core/tests/` |
| Corpus | the whole `HEIC/` folder converts | `core/tests/corpus.rs` (ignored by default) |
| Manual | phone upload, drag-out, firewall | checklist below |
| Performance | cold start, throughput, RAM | benchmark script |

## Corpus matrix

Run the real folder and record counts. A file is allowed to fail only if it is
genuinely unreadable, and it must be named in the report.

| Case | Expected |
| --- | --- |
| Normal `.HEIC` | converts |
| Lowercase `.heic` | converts |
| Portrait with rotation | upright, EXIF orientation = 1 |
| 10-bit / HDR | converts, no banding |
| Tiled / grid HEIC | stitched correctly |
| Duplicate stem (`IMG_1.HEIC` + `IMG_1.heic`) | `IMG_1.jpg`, `IMG_1_2.jpg` |
| Subfolder | mirrored into the batch folder |
| `.MOV` beside a HEIC | ignored, counted |
| `.MOV` only | not converted, reported as skipped |
| Corrupt file | `Error`, batch continues |
| 0-byte file | `Error`, batch continues |
| Huge image (pixel bomb) | rejected before allocation |

## Golden checks per output file

For each converted JPEG:

- [ ] Opens without error in Windows Photos and a browser.
- [ ] Width/height match the source after rotation (portrait stays portrait).
- [ ] EXIF `DateTimeOriginal` and camera model present.
- [ ] ICC profile present (Display P3 or sRGB), pixels not washed out.
- [ ] Orientation tag is `1`.
- [ ] File mtime equals the source mtime.
- [ ] File size is plausible (not 0, not absurdly large).

For WebP and PNG, the same checks apply except where the format cannot carry a field;
that limitation is documented rather than hidden.

## Commands (Phase 1)

```sh
cd core

# fast tests, no personal data
cargo test

# real corpus (local only; skipped in CI because HEIC/ is git-ignored)
cargo test -- --ignored corpus

# manual, visible output
cargo run --release -- "../HEIC" \
  --out "$HOME/Desktop/HEIC Converted/manual" \
  --format jpeg --overwrite
```

## Manual checklist (Phases 2–4)

1. Drop a folder with subfolders → structure mirrored.
2. Drop all 316 files → progress moves, UI stays responsive.
3. Kill the app mid-batch → only `.part` files remain; no truncated `.jpg`.
4. Re-run → all files skipped.
5. Toggle overwrite → files replaced.
6. Switch format per batch → extension and encoder change.
7. Phone: iPhone Safari upload works.
8. Phone: Android Chrome upload works.
9. Phone: upload 20 photos in one go → all arrive.
10. Stop receiver → URL stops responding.
11. Wrong token → 404, no file written.
12. Oversized upload → rejected with a clear message.
13. Turn Wi-Fi off → LAN page unreachable, desktop conversion still works.
14. Tunnel on → PIN required; tunnel off → LAN only.

## Performance measurement

| Metric | Method |
| --- | --- |
| Cold start | video at 60 fps or `Measure-Command` around the exe launch |
| Throughput | `time` the corpus run; divide by file count |
| Peak RAM | Task Manager → Details → peak working set |
| Installer size | file properties of the built artefact |

Record results in `docs/audits/` with the machine spec, because "fast" is meaningless
without a baseline.

## CI plan (GitHub Actions)

- `windows-latest` + `ubuntu-latest`.
- Steps: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `npm ci` +
  `npm run build` (frontend), `cargo build --release`.
- No personal photos in CI. Use the small licence-clean fixtures only.
- Caching: Cargo registry + `target/`, npm cache.
- Nightly job may run the corpus if the owner ever adds a private runner; default CI
  cannot see `HEIC/`.

## Definition of a green pass

- All unit/integration tests pass on Windows and Linux.
- Corpus results recorded: converted / skipped / errors, with reasons.
- No file in the output is truncated, mis-rotated, or missing its colour profile.
- Performance within budget, or the miss is documented with a cause.
