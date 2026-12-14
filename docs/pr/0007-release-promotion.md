# feat: promote release build into the LAN branch

**Branch:** `feat/0007-release-promotion` -> `feat/0004-lan-upload`
**Merge method:** squash (message: [0007-release-promotion.merge.txt](0007-release-promotion.merge.txt))
**Stacked on:** PR #1 and PR #2 were merged into their feature-branch bases; this promotes
the release work to the next branch in the stack.
**Review round:** 1

## Summary

- Carry the already-reviewed PR #2 release changes into `feat/0004-lan-upload`.
- The base already contains the friendly URL work from PR #1, so this compares only the
  release delta: idle stop, temp cleanup, the origami half-diamond icon, local-time
  timestamps, and current-stable Rust fixes.
- No new runtime behavior is introduced by this promotion PR.

## Why

PR #2 was merged into `feat/0005-friendly-phone-url`, while PR #1 had already been merged
into `feat/0004-lan-upload`. That correctly completed the two stacked PRs, but left their
merge results on separate feature branches. This PR carries the release delta into the
next base branch without rewriting either merged history.

## How

1. Use the merged feature branch as this PR's head and `feat/0004-lan-upload` as its base.
2. Keep PR #1 and PR #2 immutable; the new branch is a forward-only promotion.
3. Rerun CI on this exact base/head pair.

## Where to look

| Risk | Change | If it is wrong | Caught by |
| --- | --- | --- | --- |
| Release code missing from the target branch | Compare `feat/0004-lan-upload...feat/0007-release-promotion` | The target branch lacks the reviewed idle stop, cleanup, icon or timestamp fix | PR diff; release build and upload test |
| Duplicate earlier feature changes | Three-dot PR diff from the already-merged base | A reviewer sees unrelated PR #1 content again | Compare view should show only release changes |

## Testing

- [x] Latest Windows release build succeeded: exe, MSI and NSIS setup produced.
- [x] Final exe launched; phone upload returned `1 saved`, converted a HEIC, and cleaned its
      temp run folder on exit.
- [x] Rust Windows and Ubuntu, gitleaks, cargo audit, dependency review, PR title and
      guardrail checks passed on the merged PR heads.
- [ ] CI on this promotion branch: pending.
- [ ] Real iPhone/Android upload (A2): still open.

## Security audit

```
Security audit - 2026-12-14 (release promotion)
Secrets:      latest gitleaks check passed; no new secret-bearing files
Dependencies: core cargo audit clean; app has the documented chrono warning
Injection:    no new runtime code; existing fixed upload routes and sanitised paths
Auth:         no new route; upload-only LAN model unchanged
DoS:          idle stop and file/request/run caps unchanged
Privacy:      temp copies deleted on clean exit; no telemetry
Threat model: unchanged; docs/06-security.md remains current
Blocking findings: A2 real-phone test; unsigned installer and drag-out remain release decisions
```

Guardrail files touched: none in this promotion diff. No `guardrails-reviewed` label is
required by the guardrail workflow for this PR.

## Owner questions

- none

## Risk and rollback

- Risk: **low**. This promotes code already reviewed and tested in PR #2; the base includes
  PR #1. CI reruns against the exact combined tree.
- Data or output impact: none from the promotion itself.
- Rollback: revert the squash commit; PR #2 remains preserved in its original feature branch.

## Audit

- [2026-12-14 release readiness](../audits/2026-12-14-release-promotion.md)
