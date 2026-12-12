<!-- Title = Conventional Commit: type(scope): summary. Keep each section short. -->

## What

<!-- What changes for the user or the codebase, in 1-3 bullets. -->

-

## Why

<!-- The problem or request behind it. Link the ADR / owner decision. -->

-

## How

<!-- The approach and anything a reviewer could trip over. -->

-

## Where to look

<!-- The riskiest changes first. Each with what breaks if it is wrong and the
     test or check that would catch it. -->

| Risk | Change (file:line) | If it is wrong | Caught by |
| --- | --- | --- | --- |
| | | | |

- Guardrail files touched (`.github/`, `CLAUDE.md`, `SECURITY.md`, `.gitignore`, `.editorconfig`): <!-- none, or the list. The owner reads them and adds the `guardrails-reviewed` label. -->

## Checklist

**Security (first, always: CLAUDE.md section 9)**

- [ ] `gitleaks detect --no-git` (or `git secrets --scan`): clean
- [ ] `git diff` has no tokens, keys, passwords, cookies, `.env` files, or private URLs
- [ ] `cargo audit`: clean, or every advisory explained
- [ ] No shell string built from user input; arguments go as a vector
- [ ] Uploaded names sanitised; every write stays inside the batch folder
- [ ] File, pixel and memory caps set and tested (when the server exists)

**Quality**

- [ ] `cd core && cargo fmt --check`: clean
- [ ] `cd core && cargo clippy --all-targets -- -D warnings`: clean
- [ ] `cd core && cargo test`: <!-- N passed -->
- [ ] Real corpus run, if the conversion path changed: <!-- 316/316, 0 failed, X s -->
- [ ] New docs code page under `docs/code/` for any new module

**Owner gate**

- [ ] ADR added or updated for every real decision
- [ ] `docs/audits/<date>-<pass>.md` written
- [ ] `CHANGELOG.md` `Unreleased` updated
- [ ] `docs/pr/NNNN-<slug>.md` filled in
- [ ] Owner questions listed below (or "none")
- [ ] Risk and rollback stated below

## Security audit

<!-- Copy the sign-off block from CLAUDE.md section 9.7 and fill it in. -->

```
Security audit - <date>
Secrets:      gitleaks clean / exception: ...
Dependencies: cargo audit clean / exception: ...
Injection:    no shell, HTML escaped, paths confined
Auth:         upload-only, token 128-bit, limits on (or "no server yet")
DoS:          file/pixel/memory caps tested (or "no server yet")
Privacy:      no telemetry, logs clean
Threat model: docs/06-security.md updated? yes/no
Blocking findings: none / list
```

## Owner questions

<!-- Number them Q1, Q2... and give a recommended answer where you can. -->

- none

## Risk and rollback

- Risk: <!-- low / medium / high, and why -->
- Data or output impact: <!-- none, or what changes on disk -->
- Rollback: revert the squash commit <!-- plus any manual steps -->
