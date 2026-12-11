# Architecture Decision Records (ADRs)

An ADR is a short note that answers: **what did we decide, why, and what did we give
up?** We write one for every choice that would be expensive to reverse.

Rules:

- One decision per file, numbered `NNNN-kebab-title.md`.
- Status is `Proposed`, `Accepted`, or `Superseded by NNNN`.
- Accepted ADRs are history. Do not rewrite them; add a new one that supersedes.
- Every ADR has the same four sections: Context, Decision, Consequences, Alternatives.

## Index

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-native-stack.md) | Tauri 2 + Rust as the native stack | Accepted |
| [0002](0002-heic-decoder.md) | Pure-Rust HEIC decoding, corpus-validated | Proposed |
| [0003](0003-phone-transfer.md) | Local HTTP page, not a hosted website | Accepted |
| [0004](0004-output-layout.md) | `Desktop\HEIC Converted\<timestamp>\` | Accepted |
| [0005](0005-output-format.md) | Format chosen per batch | Accepted |
| [0006](0006-native-drag-out.md) | Drag-out is a spike; reveal/open ships first | Proposed |
| [0007](0007-security-model.md) | Token-scoped, upload-only, on-demand server | Accepted |
