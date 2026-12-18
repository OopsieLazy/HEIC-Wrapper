# Architecture Decision Records (ADRs)

An ADR is a short note that answers: **what did we decide, why, and what did we give
up?** We write one for every choice that would be expensive to reverse.

Rules:

- One decision per file, numbered `NNNN-kebab-title.md`.
- Status is `Proposed`, `Accepted`, or `Superseded by NNNN`.
- Accepted ADRs are history. Do not rewrite them; add a new one that supersedes.
- An ADR's **status** may be amended (for example `Superseded in part by NNNN`) without
  rewriting its decision.
- Every ADR has the same four sections: Context, Decision, Consequences, Alternatives.

## Index

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-native-stack.md) | Tauri 2 + Rust as the native stack | Accepted |
| [0002](0002-heic-decoder.md) | Pure-Rust HEIC decoding, corpus-validated | Accepted (8-bit) |
| [0003](0003-phone-transfer.md) | Local HTTP page, not a hosted website | Accepted; access amended by 0011 |
| [0004](0004-output-layout.md) | `Desktop\HEIC Converted\<timestamp>\` | Accepted |
| [0005](0005-output-format.md) | Format chosen per batch | Accepted; amended by 0008 |
| [0006](0006-native-drag-out.md) | Drag-out is a spike; reveal/open ships first | Superseded in part by 0009 |
| [0007](0007-security-model.md) | Token-scoped, upload-only, on-demand server | Superseded in part by 0011 |
| [0008](0008-webp-lossless.md) | WebP is lossless in v1 | Accepted |
| [0009](0009-drag-out-required.md) | Results list with drag-out is required | Accepted |
| [0010](0010-engineering-process.md) | GitHub Flow, Conventional Commits, squash merges, staged review | Accepted |
| [0011](0011-friendly-lan-name.md) | `nottco.local` over mDNS, open upload-only server, run caps | Accepted |
| [0012](0012-native-drag-crate.md) | Native drag-out via the `drag` 2.2 crate, copy mode, validated paths | Accepted |
| [0013](0013-unsigned-releases.md) | Ship Windows builds unsigned with published SHA256 checksums | Accepted |
