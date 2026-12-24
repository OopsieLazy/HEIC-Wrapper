# chore: refresh safe dependencies for the v0.1.0 build

**Branch:** `chore/0026-dependency-refresh` -> `main`
**Merge method:** squash (message: [0026-dependency-refresh.merge.txt](0026-dependency-refresh.merge.txt))
**Review round:** 1

## Summary

- Consolidate the safe Dependabot updates into one branch from latest `main`:

  | Dependabot PR | Update | Files |
  | --- | --- | --- |
  | #17 | `actions/dependency-review-action` 5.0.1 (pinned SHA) | `.github/workflows/ci.yml` |
  | #18 | `amannn/action-semantic-pull-request` 6.1.4 (pinned SHA) | `.github/workflows/pr-title.yml` |
  | #25 | `tauri-build` 2.8.1 | `app/src-tauri/Cargo.lock` |
  | #26 | `@tauri-apps/cli` 2.13.1 | `app/package-lock.json` |
  | #27 | `tokio` 1.54.2 | `app/src-tauri/Cargo.lock` |
  | #28 | `qrcode` 0.15.0 | `app/src-tauri/Cargo.toml` + lock |
  | #29 | `tauri` 2.13.1 | `app/src-tauri/Cargo.lock` |
  | #30 | `mdns-sd` 0.23.0 | `app/src-tauri/Cargo.toml` + lock |
  | #31 | `heifer` 1.6.2 | `core/Cargo.lock` **and** `app/src-tauri/Cargo.lock` |

- Defer the major upgrades until after `v0.1.0`: #19 (`setup-node` 7),
  #20 (`dirs` 7), #21 (`checkout` 7), #22 (`walkdir` 3), #32 (`vite` 8).
- Regenerate `THIRD_PARTY_NOTICES.md` from locked metadata: **532** external crates,
  no missing licence; the Tauri refresh removed the old `chrono` / duplicate `jiff`
  lock entries.
- Refresh the final Windows release artifacts, `docs/09-release.md`,
  `docs/releases/v0.1.0.md`, `docs/05-testing.md`, `docs/06-security.md`,
  `docs/03-implementation.md`, `app/README.md`, `CHANGELOG.md`, and the PR index.
- Close all 14 open Dependabot PRs (#17-#22, #25-#32) and open this single PR.

## Why

Dependabot opened 14 separate PRs against a moving `main`. Applying them one by one
creates lockfile conflicts and noisy review, and some of their lockfile diffs were
generated from older base commits. One reviewed dependency-refresh pass keeps the
`v0.1.0` release reproducible; major version jumps stay out of the release candidate.
Audit: [2026-12-23-dependency-refresh](../audits/2026-12-23-dependency-refresh.md).

## Testing

- [x] `cargo fmt --all -- --check` (`core`, `app/src-tauri`).
- [x] `cargo clippy --all-targets -- -D warnings` (`core`, `app/src-tauri`).
- [x] `cargo test` (`core`): 17 passed, 0 failed, 1 ignored; (`app/src-tauri`): 15 passed.
- [x] `cargo test --release --test corpus -- --ignored --nocapture`: 316/316 converted,
      0 failed, 83.7 s, 1,476.3 MB out.
- [x] `cargo audit` (`core`): no findings; (`app/src-tauri`): 0 vulnerabilities, 3 allowed
      unmaintained warnings (`zbus_names`, `zvariant`, `zvariant_derive`).
- [x] `npm ci`, `npm run build`, `npm audit --omit=dev`: clean, CLI 2.13.1.
- [x] `npm run tauri build`: final Windows exe + NSIS + MSI built (sizes/hashes in
      `docs/09-release.md`).
- [x] Release exe launched and process stayed alive for the 5-second check, then closed.
- [x] `THIRD_PARTY_NOTICES.md` regenerated from both locked `cargo metadata` outputs.

## Security audit

```
Security audit - 2026-12-23 (dependency refresh)
Secrets:      no secrets added; manual diff scan clean (gitleaks not installed)
Dependencies: only existing crates/actions updated, no new crate; lockfiles reviewed;
              cargo audit 0 vulnerabilities + 3 allowed transitive unmaintained warnings;
              npm audit --omit=dev 0 vulnerabilities; action SHAs match upstream tags
Injection:    no runtime code paths changed; no shell/HTML additions
Auth:         upload-only server and caps unchanged; app tests green
DoS:          file/pixel/byte caps unchanged and tested (15 app tests)
Privacy:      no telemetry, logging or network changes; THIRD_PARTY_NOTICES refreshed
Threat model: docs/06-security.md updated for the 3-warning audit state
Blocking findings: none; guardrail label "guardrails-reviewed" required for workflow files
```

Guardrail files touched: `.github/workflows/ci.yml`, `.github/workflows/pr-title.yml`.
The owner must add the `guardrails-reviewed` label before merging.

## Risk and rollback

- Risk: **low-medium** — patch/minor dependency bump, including 0.x minor updates to
  `qrcode` and `mdns-sd`; rollback is reverting the squash commit (Dependabot branches
  remain on the remote until deleted).
