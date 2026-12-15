# ADR-0005 — Output format chosen per batch

- **Status:** Accepted (2026-12-10); encoder detail superseded in part by
  [ADR-0008](0008-webp-lossless.md)
- **Deciders:** owner

## Context

Different jobs need different formats: a website wants small files, an archive wants
lossless, a modern site may prefer WebP. A single hard-coded format would force a
second tool.

## Decision

The UI asks for a format **once per batch**, with a remembered default:

| Preset | Encoder settings | Use |
| --- | --- | --- |
| JPEG (default) | q95, 4:4:4, optimise | websites, universal |
| WebP | q90 | smaller modern web |
| PNG | lossless, compression 6 | editing/archive |

The phone page shows the same three choices, defaulting to the last used on the PC.

## Consequences

**Good**

- One app covers web, archive, and modern-web needs.
- The default is the safest, most compatible option.
- The choice is explicit, so output is predictable.

**Bad**

- One more control in the UI.
- Metadata support differs by format; PNG/WebP EXIF/ICC handling must be tested and any
  gap documented (see the Phase 0 audit).
- Lossy WebP may require a C encoder (`libwebp`) because the pure-Rust `image` crate
  encodes WebP losslessly. To verify in Phase 1; if true, either ship lossless WebP or
  accept one small C dependency.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| JPEG only | no lossless/archive path; larger files for modern sites |
| Always ask per file | noisy; most batches are uniform |
| Guess from the source | surprising output |
