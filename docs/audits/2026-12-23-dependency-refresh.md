# 2026-12-23 — dependency refresh and final v0.1.0 build

**Branch:** `chore/0026-dependency-refresh`
**Addresses:** 14 open Dependabot PRs (#17–#22, #25–#32) and the final Windows
`v0.1.0` release build.

## What changed

- Consolidated nine safe updates from Dependabot on top of `origin/main` (`0420de3`):
  - `actions/dependency-review-action` 5.0.0 -> 5.0.1 (pinned SHA verified against tag)
  - `amannn/action-semantic-pull-request` 6.1.2 -> 6.1.4 (pinned SHA verified against tag)
  - `tauri` 2.13.0 -> 2.13.1, `tauri-build` 2.8.0 -> 2.8.1
    (`tauri-runtime-wry` resolves to 2.14.0, `tauri-utils` 2.11.1)
  - `@tauri-apps/cli` 2.13.0 -> 2.13.1
  - `tokio` 1.54.1 -> 1.54.2
  - `qrcode` 0.14.1 -> 0.15.0
  - `mdns-sd` 0.22.1 -> 0.23.0
  - `heifer` 1.3.0 -> 1.6.2 in **both** `core/Cargo.lock` and
    `app/src-tauri/Cargo.lock`
- Deferred five major updates until after `v0.1.0`: `actions/setup-node` 4 -> 7 (#19),
  `dirs` 6 -> 7 (#20), `actions/checkout` 5 -> 7 (#21), `walkdir` 2 -> 3 (#22),
  `vite` 6 -> 8 (#32).
- Regenerated `THIRD_PARTY_NOTICES.md` from both locked `cargo metadata` graphs:
  **532** external crates, no missing licence expressions.
- Updated `docs/09-release.md`, `docs/releases/v0.1.0.md`, `docs/05-testing.md`,
  `docs/06-security.md`, `docs/03-implementation.md`, `app/README.md`, `CHANGELOG.md`,
  `docs/pr/README.md`, and added PR record 0026 and this audit.
- Rebuilt Windows release artifacts and refreshed `release/` plus checksums.

## Findings

| # | Severity | Finding | Resolution |
| --- | --- | --- | --- |
| F1 | medium | Dependabot lockfile diffs (#25, #29) were generated against older base commits and included unrelated removals. Copying them wholesale would dirty the diff and hide unrelated churn. | Applied targeted `cargo update -p ... --precise` on latest `main`; lock changes are only the intended dependency graph updates. |
| F2 | medium | #31 updated only `core/Cargo.lock`; the desktop app has a separate `app/src-tauri/Cargo.lock` that still resolved `heifer` 1.3.0. The shipped binary would not have received the decoder update. | Updated `heifer`, `heifer-hevc-dec`, and `heifer-isobmff` to 1.6.2 in the app lockfile too, then ran the app tests and the real corpus. |
| F3 | low | `THIRD_PARTY_NOTICES.md` was stale after the dependency changes (548 crates, including `chrono` and duplicate `jiff` 0.2 entries). | Regenerated from `cargo metadata --locked` for both crates using the same locale-aware name/version sort as the previous file; updated total to 532. |
| F4 | low | `npm update --package-lock-only` updated the lockfile but left installed `node_modules` at Tauri CLI 2.13.0, so a local build could use the old CLI. | Ran `npm ci` and verified `@tauri-apps/cli@2.13.1` before `npm run tauri build`. |
| F5 | low | Status docs and warning counts were stale: previous docs listed four `cargo audit` warnings including `chrono`, and old dependency versions in `app/README.md` / `docs/03-implementation.md`. | Updated all current-status docs; historical ADRs/audits/PR records left untouched. |
| F6 | medium | Major bumps (`vite` 8, `walkdir` 3, `dirs` 7, `actions/checkout` 7, `actions/setup-node` 7) would add release risk and cannot be fully exercised locally. | Deferred as documented follow-up after `v0.1.0`; their Dependabot PRs are closed with a deferral comment. |
| F7 | low | `qrcode` 0.15.0 and `mdns-sd` 0.23.0 are 0.x minor bumps; CI/unit tests pass but a real-phone upload was not repeated in this pass. | Accepted for v0.1.0 with unit/build evidence; re-test on a phone after release and keep the earlier 2026-12-14 real-phone record. |
| F8 | process | No `gh` CLI on this machine and `CLAUDE.md` forbids the agent merging/pushing without an explicit owner request. | The owner explicitly asked for the commit, push, PR creation, label and Dependabot cleanup to be completed in this session. Executed with `git` plus the GitHub REST API using the stored git credential; the new PR is left unmerged for owner review. |

## Verification

- `cargo fmt --all -- --check`: clean (`core`, `app/src-tauri`).
- `cargo clippy --all-targets -- -D warnings`: clean (`core`, `app/src-tauri`).
- `cargo test`: `core` 17 passed, 0 failed, 1 ignored; `app/src-tauri` 15 passed, 0 failed.
- `cargo test --release --test corpus -- --ignored --nocapture`: **316/316** converted,
  0 failed, **83.7 s**, 1,476.3 MB out.
- `cargo audit`: `core` no findings; `app/src-tauri` 0 vulnerabilities, 3 allowed
  unmaintained warnings (`zbus_names`, `zvariant`, `zvariant_derive`).
- `npm ci`, `npm run build`, `npm audit --omit=dev`: clean; Tauri CLI 2.13.1.
- `npm run tauri build`: final Windows exe + NSIS + MSI built (4m 23s release
  compile); `release/` refreshed with the new artifacts and checksums.
- Release exe launched: process stayed alive for the 5-second launch check, then closed
  cleanly. Exact sizes/hashes in `docs/09-release.md`.
- `cargo metadata --locked`: 532 external unique crates, 0 missing licences.
- `git diff` reviewed for secrets/paths; no `HEIC/`, `converted/`, `.env*`, keys, or
  `release/` in tracked changes. `gitleaks` is not installed on this machine (manual
  diff scan only).

## Security checklist

- [x] Secrets: no secret added; `.gitignore` unchanged and still covers personal data.
- [x] Dependencies: no new crate/package; lockfiles updated and committed-to-be;
      `cargo audit` 0 vulnerabilities / 3 accepted warnings; `npm audit --omit=dev` 0;
      pinned action SHAs verified against upstream tags.
- [x] Injection: no runtime code changed.
- [x] Auth: upload-only server routes and caps unchanged; 15 app tests pass.
- [x] DoS: file/pixel/byte caps unchanged and tested.
- [x] Privacy: no telemetry/logging/network change; notices refreshed.
- [x] Threat model: `docs/06-security.md` updated (3 warnings, `chrono` gone).
- [x] Guardrail gate: `.github/workflows/ci.yml` and `pr-title.yml` changed; owner added
      the `guardrails-reviewed` label before merge (guardrails check passed).

## Post-merge record (2026-12-23)

- PR #33 merged into `main` at `424b8c9` (`Merge pull request #33`); merged tree
  `1628d027379e6316382ea886406c1098ef16d7e5` is identical to the tested build commit
  `28a3363`.
- `main` CI run #63 passed all checks (security, Rust Ubuntu, Rust Windows, app,
  frontend). PR-title and guardrails checks passed before merge.
- Branch cleanup: all stale remote branches deleted (remote now has only `main`);
  12 stale local branches deleted; local `ci/0020-linux-app` (`6636214`) retained as an
  unmerged local-only Linux CI draft.
- Release verification: all four `release/SHA256SUMS.txt` lines match the files on disk;
  one typo in that ignored checksum file was fixed during verification. The committed
  docs already had the correct hashes.
- **Not yet published:** `v0.1.0` tag and GitHub Release (owner-gated; see
  [../10-final-state.md](../10-final-state.md) and [../09-release.md](../09-release.md)).

## Not done / open

- Linux packaging (`AppImage` / `.deb`) and a real Linux drag/runtime check remain open.
- Clean-VM install/upgrade/uninstall check remains open.
- Real-phone upload not repeated on `mdns-sd` 0.23.0 / `qrcode` 0.15.0.
- Tag `v0.1.0` and publish the GitHub Release remain owner-gated.
- `release/` and `SHA256SUMS.txt` are local/ignored artifacts, not committed.
