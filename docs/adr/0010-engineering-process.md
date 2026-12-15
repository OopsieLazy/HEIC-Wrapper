# ADR-0010 — GitHub Flow, Conventional Commits, squash merges, and a staged review loop

- **Status:** Accepted (2026-12-11)
- **Deciders:** owner
- **Consulted:** admin pass, developer pass
- **Reference:** the owner's LeMuse repo (`docs/adr/0006-engineering-process.md`)

## Context

The owner asked for "proper PRs, following what professionals would coordinate
too". The repo already has good docs, ADRs and audits, but no process around
them: one commit on `main`, everything else uncommitted, no PR template, no CI,
and no rule for how a change gets from a branch to `main`.

The owner also chose to run the project with one human and an AI agent. The
process must keep the human in control without burying a small project in
ceremony.

## Decision

| Concern | Standard |
| --- | --- |
| Branching | GitHub Flow: protected `main`, short-lived `type/NNNN-slug` branches, SemVer tags later |
| Commits | Conventional Commits 1.0, small and single-concern |
| Merging | Squash merge; the PR title is the commit message; delete the branch after |
| Decisions | MADR-style ADRs in `docs/adr/`; accepted ADRs are not rewritten |
| Reviews | Proposal -> admin pass -> developer pass -> owner gate |
| Records | `CHANGELOG.md` (Keep a Changelog), `docs/audits/`, `docs/pr/` |
| CI | GitHub Actions on Ubuntu and Windows: fmt, clippy `-D warnings`, tests, `cargo audit`, gitleaks, dependency review, PR-title lint |
| Guardrails | a PR that changes CI, `CLAUDE.md`, `SECURITY.md`, or ignore files needs the owner's `guardrails-reviewed` label |
| PR size | aim for under about 400 changed lines; a first skeleton PR may exceed it |
| Agent | never commits, pushes, or merges; it prints the full command set |

### Why these pieces

- **GitHub Flow, not Git Flow.** Git Flow is for supporting several shipped
  versions at once. This project has one line of development.
- **Squash merge.** One PR becomes one revertible commit. The PR title has to be
  a Conventional Commit, so a bot lints it.
- **Conventional Commits.** The changelog and, later, release notes can be
  generated instead of hand-written.
- **Owner gate.** GitHub will not let an author approve their own PR. The agent
  therefore never merges; the owner is the required reviewer in `CODEOWNERS`.
- **Guardrail label.** CI and `CLAUDE.md` are how the agent is kept honest. A
  change to them must be read by a human with write access before merge.
- **Staged review.** The admin pass looks for the wrong shape (architecture,
  security, scope). The developer pass looks for the wrong details (bugs,
  tests, naming). They catch different things.

## Consequences

**Good**

- An auditable history: one PR record, one squash commit, one changelog line.
- Safe rollback: revert one commit.
- The owner can review in minutes because `docs/pr/` and the PR template say
  where the risk is.
- Security is a gate, not a footnote.

**Bad**

- Process overhead on tiny changes. A typo fix may skip the ADR, but never the
  review note.
- The guardrail label needs a human with write access; that is the point.
- Two CI operating systems cost more minutes than one. The converter is
  cross-platform, so the cost is justified.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Commit straight to `main` | no owner gate, no review record |
| Git Flow with `develop` and `release/*` | too heavy for one shipped line |
| semantic-release | no human gate by default; the owner wants to approve |
| Merge commits instead of squash | noisy history; harder to revert one change |
| No guardrail check | an agent could weaken CI or its own rules unnoticed |
| Rely on prose in `CLAUDE.md` alone | guidance is not enforcement; put the gate in CI |

## Action items

1. [x] PR template, issue templates, `CODEOWNERS`, CI, PR-title lint, guardrails.
2. [x] `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, `docs/pr/`.
3. [x] Update `CLAUDE.md` with the PR workflow and the owner's code voice.
4. [ ] Owner: create the branch, push, open the PR, configure the `main` ruleset
       (require a PR, require checks, block force-push), and add the
       `guardrails-reviewed` label.
