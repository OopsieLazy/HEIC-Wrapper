# ADR-0002 — Pure-Rust HEIC decoding, validated by corpus

- **Status:** Proposed (2026-12-10) — becomes Accepted after the Phase 1 corpus run
- **Deciders:** owner, agent

## Context

HEIC decoding is the core risk. Options:

| Option | Licence | Build | Maturity |
| --- | --- | --- | --- |
| `heifer` 1.3 | MIT/Apache | pure Rust, no C | young but 1.x |
| `heic-rs` 0.1 | MIT/Apache | pure Rust, no C | very young, very fast |
| `libheif-rs` 3.0 | LGPL (libheif), GPL codec plugins in practice | C toolchain / vcpkg / CMake | mature |

The owner may share the binary, so copyleft obligations matter. The machine has no
ImageMagick and we do not want to require a C toolchain to build a small utility.

## Decision

1. Use **`heifer`** as the primary decoder. It is pure Rust, `#![forbid(unsafe_code)]`,
   MIT/Apache, supports HEIC + AVIF, and exposes pixel/memory limits — important because
   phone uploads are untrusted.
2. Run a **bake-off** against `heic-rs` on the real 316-photo corpus in Phase 1
   (correctness first, then speed).
3. Keep `libheif-rs` as a **feature-gated fallback only** if the corpus proves a
   correctness gap. Do not ship it by default.

`heic-rs` is downloaded and available; `heifer` 1.3.0 is verified on crates.io.

## Consequences

**Good**

- No C toolchain, no vcpkg, no GPL encoder in the default build.
- Smaller, simpler cross-platform build.
- Memory limits reduce the blast radius of a malicious file.

**Bad**

- Young decoders may miss rare iPhone variants; the corpus test is mandatory.
- If a gap appears, the fallback adds LGPL/GPL considerations and a C build.

## Validation gate

Phase 1 is not done until:

- 100% of readable corpus files decode, or every failure is explained.
- Rotation, 10-bit, and tiled/grid files are correct.
- Speed is within the 400 ms/file budget.

If the gate fails, supersede this ADR with a `libheif` fallback decision.
