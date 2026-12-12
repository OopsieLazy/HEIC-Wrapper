# Contributing

This project is run by one owner with an AI coding agent. Human and agent
contributors follow the same rules. The long version is in [CLAUDE.md](CLAUDE.md)
and [ADR-0010](docs/adr/0010-engineering-process.md).

## The short version

1. **Branch from `main`:** `type/NNNN-short-slug`.
   Types: `feat/`, `fix/`, `docs/`, `chore/`, `refactor/`, `test/`, `ci/`.
   Example: `feat/0002-phase-1-converter`.
2. **Decide first.** Anything architectural gets an ADR in `docs/adr/`. Copy the
   shape of an existing one: context, decision, consequences, options rejected.
3. **Commit** with [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/),
   one concern per commit. Examples:
   - `feat(core): add atomic output writes`
   - `fix(paths): reject parent-directory escapes`
   - `docs(security): record the Phase 1 sign-off`
4. **Review loop:** an admin pass (architecture, risk) then a developer pass
   (correctness, tests). Fix or defer every finding. Write the result in
   `docs/audits/<date>-<pass>.md`.
5. **Open the PR** with the template. The title must be a Conventional Commit,
   because a squash merge uses it as the commit message.
6. **Owner gate:** the owner reads the PR, approves, and squash-merges. The agent
   never commits, pushes, or merges; it prints the commands instead.
7. **After merge:** delete the branch, update `CHANGELOG.md` and the audit log.

## What CI checks

| Check | Command |
| --- | --- |
| Format | `cd core && cargo fmt --all -- --check` |
| Lints | `cd core && cargo clippy --all-targets -- -D warnings` |
| Tests | `cd core && cargo test` |
| Dependencies | `cd core && cargo audit` |
| Secrets | `gitleaks git .` |
| PR title | Conventional Commit, checked by the `PR title` workflow |
| Guardrails | changing `.github/`, `CLAUDE.md`, `SECURITY.md`, `.gitignore` or `.editorconfig` needs the owner's `guardrails-reviewed` label |

## Security comes first

Read [SECURITY.md](SECURITY.md) and [docs/06-security.md](docs/06-security.md)
before touching file paths, the decoder, or the phone server.

- Never commit photos, `HEIC/`, `converted/`, `.env*`, keys, or tokens.
- Never build a shell command from user input. Pass an argument vector.
- Every filesystem write must stay inside the batch folder.
- A PR is not mergeable until the security checklist in the PR template passes.

## Working with the agent

- Ask for clarification instead of guessing.
- Explain every change as if the reader is new, and put the long version in
  `docs/code/`.
- Push back on a request that would add a web app, a cloud dependency, a secret,
  or a third-party upload of personal photos.
- The agent must never run `git add`, `git commit`, `git push`, or a merge. It
  prints the full command set at the end of every pass.
