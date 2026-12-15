# chore: add the engineering process and PR gates (#1)

**Branch:** `chore/0001-engineering-process` -> `main`
**Merge method:** squash (message: [0001-engineering-process.merge.txt](0001-engineering-process.merge.txt))
**Review round:** 1

## Summary

- Add the process around the existing docs: GitHub Flow, Conventional Commits,
  squash merges, and a staged review loop (ADR-0010).
- Add the files a professional repo needs on day one: PR and issue templates,
  `CODEOWNERS`, `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, and `docs/pr/`.
- Add CI on Ubuntu and Windows: format, clippy, tests, `cargo audit`, gitleaks,
  dependency review, PR-title lint, and a guardrail label gate.

This PR is **additive only**. No Rust code, no docs rewrite, no behaviour change.

Closes: n/a (process foundation)

## Type of change

- [ ] feat: new capability
- [x] chore / ci / docs
- [ ] fix
- [ ] Breaking change

## Decisions and review loop

- ADR: [0010](../adr/0010-engineering-process.md) (accepted)
- Review: admin pass (shape, security, scope), then developer pass (YAML, links,
  command correctness). Findings are listed in the audit note for the pass.
- The process is adapted from the owner's LeMuse repo, not copied: no npm, W3C,
  hooks, or release workflows that this repo does not use yet.

## Testing

- [x] YAML parses: `.github/workflows/*.yml`, `.github/ISSUE_TEMPLATE/*.yml`
- [x] All relative links in the new files resolve
- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
      `cargo audit` were re-run on the working tree: clean (16 tests)
- [x] Audit written: [2026-12-11-process.md](../audits/2026-12-11-process.md)
- [ ] CI has not run yet (no remote PR until the owner pushes)
- [ ] `guardrails-reviewed` label not added yet (owner action)

## Security audit

```
Security audit - 2026-12-11
Secrets:      gitleaks unavailable locally; manual scan clean
Dependencies: cargo audit clean (no dependency change in this PR)
Injection:    no shell built from input; CI passes arguments, not strings
Auth:         no server yet
DoS:          no decoder or upload path changed
Privacy:      no telemetry; no personal data added
Threat model: docs/06-security.md unchanged in this PR; see PR 0002
Blocking findings: none
```

Guardrail files touched: `.github/**`, `CONTRIBUTING.md`, `SECURITY.md`,
`CLAUDE.md` (in PR 0002), `.gitignore` (unchanged). The owner must read them and add
the `guardrails-reviewed` label.

## Owner questions

| # | Question | Recommendation |
| --- | --- | --- |
| Q1 | Accept ADR-0010 (GitHub Flow, Conventional Commits, squash, staged review)? | Accept |
| Q2 | Create the labels `type: bug`, `type: feature`, `type: decision`, `status: triage`, `guardrails-reviewed`? | Yes |
| Q3 | Turn on private vulnerability reporting in the repo settings? | Yes |
| Q4 | Protect `main`: require a PR, require CI, block force-push? | Yes |

## Risk and rollback

- Risk: **low**. New files only; no runtime path changes.
- Data or output impact: none.
- Rollback: revert the squash commit.

## Files

- `.github/pull_request_template.md`
- `.github/ISSUE_TEMPLATE/{bug,feature,decision,config}.yml`
- `.github/CODEOWNERS`
- `.github/workflows/{ci,pr-title,guardrails}.yml`
- `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`
- `docs/adr/0010-engineering-process.md`
- `docs/audits/2026-12-11-process.md`
- `docs/pr/README.md`, this record, and its `.merge.txt`
