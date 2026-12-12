# Changelog

All notable changes to this project are documented here. Format:
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/). Versioning:
[SemVer](https://semver.org/). The first tagged release is `0.1.0`, the Phase 0
baseline; the conversion engine and the app will follow in later entries.

## [Unreleased]

### Added

- Engineering process: GitHub Flow branches, Conventional Commits, squash
  merges, PR-title lint, CI on Windows and Linux, dependency review, and a
  guardrail gate for changes to CI, `CLAUDE.md`, `SECURITY.md`, and ignore files
  (ADR-0010).
- `CONTRIBUTING.md`, `SECURITY.md`, PR and issue templates, `CODEOWNERS`, and
  `docs/pr/` records with the exact squash message for each PR.
- `docs/adr/0010-engineering-process.md`.

### Changed

- `CLAUDE.md` now records the owner's code voice, the PR workflow, and the rule
  that the agent commits or pushes only when the owner asks in that session.

## [0.1.0] - 2026-12-10

### Added

- Phase 0: project overview, architecture, roadmap, implementation plan,
  how-it-works, testing, security threat model, glossary, and nine ADRs.
