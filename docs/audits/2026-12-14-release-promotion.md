# Audit — release promotion (2026-12-14)

## Scope

Promote the release changes from the merged `feat/0005-friendly-phone-url` stack into
`feat/0004-lan-upload`. PR #1 and PR #2 have already been merged into those feature-branch
bases. This forward-only promotion preserves both merge commits.

## Review

- The target branch contains PR #1; the source branch contains PR #2.
- The expected diff is only the release increment: idle auto-stop, temp cleanup, the
  half-diamond origami icon, local-time batch naming, and the stable-Rust compatibility
  cleanup.
- No runtime code is changed by this promotion branch itself.
- The final Windows exe was rebuilt and launched. A real HEIC upload converted successfully,
  local-time folder naming was observed, and the temp upload folder was removed on exit.

## Security and verification

- Latest hosted Rust Windows and Ubuntu jobs passed.
- Latest Gitleaks, Cargo audit, dependency review, PR-title and guardrail jobs passed on the
  merged PR heads.
- This promotion PR must receive its own CI run before it is considered ready.
- No new endpoint, dependency, credential, or filesystem path is introduced.

## Remaining release gates

- Real iPhone/Android upload (A2) remains unverified.
- Installer is unsigned; SmartScreen warning is expected.
- Native drag-out remains required by ADR-0009.
- Linux build and firewall UX remain unverified.

## Verdict

**Safe to review as a branch promotion. Not a public release approval.** The owner still
reviews and merges the stack; this agent does not merge.
