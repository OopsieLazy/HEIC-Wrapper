# Security

## Reporting

Report vulnerabilities privately through GitHub's **private vulnerability
reporting** on
<https://github.com/OopsieLazy/HEIC-Wrapper/security>
(Security -> Report a vulnerability). Please do not open a public issue for a
security problem.

## Design commitments

- **Local only.** Photos stay on the PC and the local network. There is no
  cloud account, no telemetry, and no third-party upload. The optional
  Cloudflare Tunnel is off by default and is the only path from outside the
  house.
- **Paths are confined.** Every output path is built from a sanitised file name
  and checked to stay inside the batch folder (`core/src/paths.rs`). `..`,
  absolute paths, NULs, and Windows reserved names are rejected or neutralised.
- **The decoder is pure Rust.** `heifer` is used with the `heic` feature only,
  and the crate is `#![forbid(unsafe_code)]`. Any future `unsafe` is reviewed
  line by line.
- **One bad file fails one job.** A corrupt or hostile HEIC never takes down the
  whole batch (`core/src/job.rs`).
- **The phone page is upload-only (Phase 3).** No route returns file bytes and
  there is no directory listing. Anyone on the LAN may upload while the listener is
  on; that is accepted (ADR-0011) because the server cannot read, list, or run
  anything. Per-file, per-request, and per-run caps bound disk and CPU use.
- **Caps before decode.** `max_file_bytes`, `max_pixels`, `max_memory_bytes`,
  and the file count are checked before any pixel is decoded.
- **Least privilege.** The Tauri window gets only the capabilities it needs.
  No plugin is added without a review.
- **AI changes are gated.** The coding agent cannot push, commit, or merge. A PR
  that changes a guardrail file (CI, hooks, ignore lists, `CLAUDE.md`,
  `SECURITY.md`) fails the `guardrails` check until the owner reads it and adds
  the `guardrails-reviewed` label.

## Gates

- Every PR: `gitleaks`, `cargo audit`, dependency review, format, clippy, tests.
- Every pass: the security checklist in [CLAUDE.md](CLAUDE.md) section 9, copied
  into the PR and the audit note.
- If a secret is ever committed, **rotate it first**, then remove it from
  history. Deleting the file is not enough.

## Supported versions

This project is pre-1.0. Security fixes land on `main`; there are no long-lived
release branches yet.
