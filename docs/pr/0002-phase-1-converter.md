# feat: add the Phase 1 HEIC conversion engine and CLI (#2)

**Branch:** `feat/0002-phase-1-converter` -> `main`
**Merge method:** squash (message: [0002-phase-1-converter.merge.txt](0002-phase-1-converter.merge.txt))
**Stacked on:** [0001](0001-engineering-process.md); merge that first
**Review round:** 1

## Summary

- Add `core/`: a GUI-free Rust crate and the `heic-drop` CLI. It converts a file
  or a folder of HEIC photos to JPEG, WebP, or PNG, keeps EXIF/ICC/orientation and
  the file date, and writes one folder per run.
- Add the Phase 1 evidence: **316/316** corpus files converted, 0 failed, 121.0 s
  at 4 workers, 412.5 MB peak RAM on a 40-file sample.
- Add the MIT licence, ADR-0008 (WebP is lossless), ADR-0009 (drag-out is
  required in Phase 2), the Phase 1 audit, and line-by-line notes in `docs/code/`.
- Update the docs and `README.md` from Phase 0 to Phase 1.

Closes: n/a (Phase 1 milestone)

## Type of change

- [x] feat: new capability
- [x] docs
- [ ] fix
- [ ] Breaking change (nothing released yet)

## How it works (short)

1. `scan` finds `.heic`/`.heif` files, case-insensitive, without following
   symlinks.
2. `decode` reads the container and decodes the HEVC image with `heifer`
   (pure Rust, 8-bit). `irot`/`imir` are applied by the decoder.
3. `encode` writes JPEG q95 4:4:4 by default, or lossless WebP/PNG.
4. `meta` copies EXIF, ICC, orientation (rewritten to 1 because the pixels are
   already rotated), and the modified time.
5. `job` runs a bounded worker pool. Each file writes to `.part`, then renames;
   one bad file fails one job, not the batch.
6. `paths` builds `Desktop\HEIC Converted\<timestamp>\` and refuses to write
   outside it.

## Decisions and review loop

- ADRs: [0008](../adr/0008-webp-lossless.md) (WebP lossless in v1),
  [0009](../adr/0009-drag-out-required.md) (drag-out required in Phase 2),
  [0002](../adr/0002-heic-decoder.md) accepted for 8-bit.
- Audit: [2026-12-10-phase-1.md](../audits/2026-12-10-phase-1.md). Findings
  B1-B6; B1 (path escape), B4 (alpha), and B6 (divide by zero) were fixed in
  this PR; B2 (WebP quality), B3 (chrono), and B5 (error path) were recorded
  and resolved or deferred with reasons.
- Review: admin pass (architecture, security, scope), then developer pass
  (correctness, tests, naming). Fixed the path-escape bug found by the admin
  pass before the corpus run.

## Testing

- [x] `cd core && cargo fmt --check`: clean
- [x] `cd core && cargo clippy --all-targets -- -D warnings`: clean
- [x] `cd core && cargo test`: **16 passed, 0 failed**
- [x] `cd core && cargo audit`: clean (after replacing `chrono` with `jiff`)
- [x] Real corpus: **316/316** converted, 0 failed, 121.0 s, 4 workers
- [x] Output check: EXIF + ICC + orientation 1 on 316/316 JPEGs; 3/3 WebP and PNG
      samples keep EXIF/ICC; RGB is used when alpha is unused
- [x] Failure checks: a 70 MB file is rejected before read; a corrupt file fails
      alone; the CLI exits 1 when any job fails
- [ ] Visual check in Windows Photos/Explorer: pending Phase 2
- [ ] Android/Linux run: pending Phase 2/3
- [ ] 10-bit/HDR, tiled/grid, rotated, and non-Apple HEIF: **unverified** (no
      fixtures)

## Security audit

```
Security audit - 2026-12-10
Secrets:      gitleaks unavailable locally; manual scan clean
Dependencies: cargo audit clean; chrono removed (RUSTSEC-2026-0543)
Injection:    no shell; clap parses arguments; no SQL/HTML/eval
Auth:         no server yet
DoS:          file cap 64 MiB; one bad file fails one job; decoded pixel cap
Privacy:      no telemetry; logs are counts and file names only
Threat model: docs/06-security.md updated; B1 path escape fixed
Blocking findings: none
```

Guardrail files touched: `CLAUDE.md` (security rules, interface rules, code
voice, PR workflow). The owner must add the `guardrails-reviewed` label.

## Owner questions

| # | Question | Recommendation |
| --- | --- | --- |
| Q1 | Accept ADR-0008 (lossless WebP only in v1)? | Accept; quality comes later if needed |
| Q2 | Accept ADR-0009 (drag-out is required in Phase 2)? | Accept |
| Q3 | Run the 10-bit/HDR and rotated-photo fixtures before Phase 2? | Yes, as a small test-only PR |

## Risk and rollback

- Risk: **medium**. A new decoder handles personal photos, but it is pure Rust,
  local-only, and writes to a new folder; the originals are never modified.
- Data or output impact: new folders under `Desktop\HEIC Converted\`; no repo
  data, no schema.
- Rollback: revert the squash commit. Already-converted output stays on the
  Desktop and can be deleted by hand.

## Files

- `core/Cargo.toml`, `core/Cargo.lock`
- `core/src/{lib,options,paths,scan,decode,encode,meta,job,report,main}.rs`
- `core/tests/corpus.rs`
- `LICENSE`
- `docs/adr/0008-webp-lossless.md`, `docs/adr/0009-drag-out-required.md`
- `docs/audits/2026-12-10-phase-1.md`, `docs/audits/README.md`
- `docs/code/core-*.md`, `docs/code/README.md`
- `README.md`, `CLAUDE.md`, `docs/00-07`, `docs/README.md`, `docs/adr/0002`,
  `0005`, `0006`, `README.md`
