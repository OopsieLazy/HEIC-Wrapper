# ADR-0008 — WebP is lossless in v1

- **Status:** Accepted (2026-12-10)
- **Deciders:** owner, agent
- **Supersedes in part:** [ADR-0005](0005-output-format.md)

## Context

ADR-0005 planned WebP at quality 90. Phase 1 checked the actual encoders. The pure-Rust
`image` crate (`image-webp`) encodes WebP **losslessly only**. Lossy WebP needs
`libwebp`, a C library with its own build step and licence surface.

The owner's priorities are a small native binary, no C toolchain, and no extra licence
obligations. JPEG already covers the "small, universal" case.

## Decision

- The WebP choice in v1 is **lossless**.
- The `quality` value is ignored for WebP. The CLI prints a note, and the UI label says
  "WebP (lossless)".
- JPEG remains the default format.
- No C dependency is added for this feature.

## Consequences

**Good**

- One toolchain: pure Rust on Windows and Linux.
- No libwebp licence review, no vcpkg/CMake on the build machine.
- Lossless WebP is still smaller than PNG for photos (measured: ~17 MB vs ~28 MB for a
  24 MP photo).

**Bad**

- Lossless WebP files are larger than lossy q90 would be.
- The "quality" control does nothing for WebP, which could confuse a user; the label and
  the CLI note are the mitigation.
- A future lossy option means adding a C dependency or a new pure-Rust encoder, and a new
  ADR.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Add `libwebp` (C) for lossy q90 | build complexity, LGPL/BSD obligations, larger surface |
| Drop WebP entirely | owner asked for it; lossless WebP is still useful |
| Pretend quality works | dishonest UI; worse than a clear label |
