# Pull request records

One file per PR: `NNNN-kebab-slug.md`. The number matches the branch and the PR.
Each record has the same shape as the PR body, plus the review result.

Next to it, `NNNN-kebab-slug.merge.txt` holds the **exact squash message**. A squash
merge turns the whole PR into one commit, so this file is what `main` will say. Keep
it a Conventional Commit, wrap at about 72 characters, and list the outcome, not the
file names.

Why keep these in the repo:

- The PR page can change or disappear; the record stays with the code.
- The audit trail shows what was decided, what was risky, and what was tested.
- The merge message is reviewable before it becomes history.

Rules:

- Write the record **before** opening the PR, and update it after the review.
- Link the ADR, the audit, and the issue.
- Copy the security sign-off block from `CLAUDE.md` section 9.7, filled in.
- State the risk and the rollback in one line each.
- Never rewrite a merged record; add a note instead.

| # | PR | Branch | Status |
| --- | --- | --- | --- |
| [0001](0001-engineering-process.md) | Engineering process and PR gates | `chore/0001-engineering-process` | Ready for review |
| [0002](0002-phase-1-converter.md) | Phase 1 converter and CLI | `feat/0002-phase-1-converter` | Stacked on 0001 |
| [0003](0003-desktop-shell.md) | Desktop shell and monitor placement | `feat/0003-desktop-shell` | Stacked on 0002 |
| [0004](0004-lan-upload.md) | Phone upload over the LAN | `feat/0004-lan-upload` | Stacked on 0003 |
| [0005](0005-friendly-phone-url.md) | Friendly `nottco.local` phone URL, open upload-only model | `feat/0005-friendly-phone-url` | Merged into 0004 by PR #1 |
| [0006](0006-release-build.md) | Idle stop, temp cleanup, new icon, release build | `feat/0006-release-build` | Merged into 0005 by PR #2 |
| [0007](0007-release-promotion.md) | Promote release build into the LAN branch | `feat/0007-release-promotion` | Merged into 0004 by PR #3 |
| [0008](0008-promote-to-main.md) | Promote Drop Station to `main` | `feat/0007-release-promotion` | Merged by PR #5 |
| [0009](0009-icon-scale.md) | Scale the app icon for the taskbar | `fix/0009-icon-scale` | Merged by PR #6 |
| [0010](0010-prompt-mark.md) | Use the triangle mark in the app prompt | `feat/0010-prompt-mark` | Merged by PR #7 |
| [0011](0011-full-audit.md) | Full build audit and real-phone test record | `docs/0011-full-audit` | Merged by PR #8 |
| [0012](0012-csp-headers.md) | Enforce CSP and phone security headers | `fix/0012-csp-headers` | Merged by PR #9 |
| [0013](0013-app-gates.md) | Check the app crate and frontend in CI | `ci/0013-app-gates` | Merged by PR #10 |
| [0014](0014-lan-hardening.md) | Harden LAN upload caps and add server tests | `fix/0014-lan-hardening` | Merged by PR #11 |
| [0015](0015-path-validation.md) | Validate file-manager paths and monitor fallback | `fix/0015-path-validation` | Merged by PR #12 |
| [0016](0016-single-instance.md) | Add a single-instance guard | `feat/0016-single-instance` | Merged by PR #13 |
| [0017](0017-firewall-hint.md) | Add a Windows Firewall hint to the phone sheet | `feat/0017-firewall-hint` | Merged by PR #14 |
| [0019](0019-hygiene.md) | Add Dependabot and tidy project metadata | `chore/0019-hygiene` | Ready for review |
| [0008](0008-promote-to-main.md) | Promote Drop Station to `main` | `feat/0007-release-promotion` | Ready for review |
| [0009](0009-icon-scale.md) | Scale the app icon for the taskbar | `fix/0009-icon-scale` | Ready for review |
| [0010](0010-prompt-mark.md) | Use the triangle mark in the app prompt | `feat/0010-prompt-mark` | Ready for review |
| [0011](0011-full-audit.md) | Full build audit and real-phone test record | `docs/0011-full-audit` | Ready for review |
| [0012](0012-csp-headers.md) | Enforce CSP and phone security headers | `fix/0012-csp-headers` | Ready for review |
| [0013](0013-app-gates.md) | Check the app crate and frontend in CI | `ci/0013-app-gates` | Ready for review |
| [0014](0014-lan-hardening.md) | Harden LAN upload caps and add server tests | `fix/0014-lan-hardening` | Ready for review |
| [0015](0015-path-validation.md) | Validate file-manager paths and monitor fallback | `fix/0015-path-validation` | Ready for review |
| [0016](0016-single-instance.md) | Add a single-instance guard | `feat/0016-single-instance` | Ready for review |
| [0017](0017-firewall-hint.md) | Add a Windows Firewall hint to the phone sheet | `feat/0017-firewall-hint` | Ready for review |
| [0021](0021-drag-out.md) | Add native drag-out for result rows | `feat/0021-drag-out` | Ready for review |
| [0022](0022-lan-cleanup.md) | Clean every phone upload run folder on exit | `fix/0022-lan-cleanup` | Ready for review |
| [0023](0023-about-menu.md) | Add an About version item to the menu | `feat/0023-about-menu` | Ready for review |
| [0024](0024-release-hygiene.md) | Record release steps, licence notices and open-item status | `docs/0024-release-hygiene` | Ready for review |
| [0025](0025-stable-rust-atomic.md) | Keep app crate clean on Rust 1.100 Clippy | `fix/0025-stable-rust-atomic` | Ready for review |
