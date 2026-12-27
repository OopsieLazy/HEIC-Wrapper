# 10 — Final state (v0.1.0)

Snapshot date: **2026-12-23** local (merge timestamp 2026-12-24 02:18 UTC).
This is the final hand-off state of Drop Station `v0.1.0` after the dependency-refresh
PR (#33) merged into `main`.

## Repository state

| Item | State |
| --- | --- |
| `main` | `424b8c954ed757d8451895cd37745dc882ba8373` — `Merge pull request #33` |
| Tested build commit | `28a3363` (`chore: refresh safe dependencies for the v0.1.0 build`) |
| Source tree | Identical on merged `main` and build commit: `1628d027379e6316382ea886406c1098ef16d7e5` |
| Open pull requests | **0** |
| Remote branches | **`main` only** |
| Local branches | `main`; `ci/0020-linux-app` — a local-only, unmerged Linux CI draft (`6636214`) retained pending owner decision; these final-state docs are prepared on `docs/0027-final-state` |
| Main CI on `424b8c9` | Run **#63 passed**: security, Rust (Ubuntu), Rust (Windows), app, frontend, guardrails, PR title |
| Tags / GitHub Releases | **0 / 0** — tag and release not yet published |

Update **2026-12-26**: the owner marked the app complete. Five Dependabot PRs that
opened after the snapshot (#34 heifer, #35 vite, #36 mdns-sd, #37 rand, #38 tokio) were
closed without merging. Open pull requests and open issues are both **0**.
`.github/dependabot.yml` was removed on the `docs/0027-final-state` branch, so once that
change is merged to `main` Dependabot will not open new version-update PRs.

## Final Windows build

The app version is `0.1.0` in `app/src-tauri/Cargo.toml`,
`app/src-tauri/tauri.conf.json`, and `app/package.json`.

The build is **unsigned by owner decision** (ADR-0013). Keep these exact files if you
publish them: rebuilding after any commit can change installer hashes. The artifacts
live in local, git-ignored `release/`.

| File | Bytes | SHA256 |
| --- | ---: | --- |
| `Drop Station.exe` | 13,947,392 | `14CADDABEB87A0C7179A9CE1B79AA85D673658EA17A346EAB83D70C33B1807D0` |
| `Drop Station_0.1.0_x64-setup.exe` | 3,250,059 | `BDE29CEB51B4DAF26391F309272D756082F2CE1E218315F4898CF25BA2BBE8F6` |
| `Drop Station_0.1.0_x64_en-US.msi` | 4,874,240 | `9F141935332112967C876A09E1460B0927939B9A41D16BFA4F0B78A10F1BFC4C` |

Also in `release/`:

- `Drop Station/` — portable folder with `Drop Station.exe`, `LICENSE`,
  `README.txt` (matching exe hash), and `THIRD_PARTY_NOTICES.md`.
- `RELEASE_NOTES.md` — copy of [releases/v0.1.0.md](releases/v0.1.0.md).
- `SHA256SUMS.txt` — all four hashes (including the portable exe) verified against
  the files on disk.

## Verification completed

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` (`core`, `app/src-tauri`) | clean |
| `cargo clippy --all-targets -- -D warnings` (`core`, `app/src-tauri`) | clean |
| `cargo test` | `core`: 17 passed, 0 failed, 1 ignored; app: 15 passed, 0 failed |
| Real corpus (`cargo test --release --test corpus -- --ignored --nocapture`) | **316/316** converted, 0 failed, **83.7 s**, 1,476.3 MB out |
| `cargo audit` | `core`: 0 findings; app: 0 vulnerabilities, 3 allowed unmaintained warnings (`zbus_names`, `zvariant`, `zvariant_derive`) |
| `npm ci`, `npm run build`, `npm audit --omit=dev` | clean; Tauri CLI 2.13.1 |
| `npm run tauri build` | final NSIS + MSI + standalone exe built (4m 23s release compile) |
| Launch check | release exe started and stayed alive for the 5-second check, then closed |
| `THIRD_PARTY_NOTICES.md` | 532 external crates, no missing licence expressions |
| Secret scan | no secrets/paths in the diff; `gitleaks` is not installed on this machine (manual scan only) |

## What is in v0.1.0

- Rust `core/` HEIC converter and CLI: JPEG q95 4:4:4, lossless WebP, lossless PNG;
  EXIF, ICC, orientation reset to 1, source mtime preserved; atomic output; per-file
  errors.
- Native Tauri 2 desktop app: 300 x 210 widget, native title-bar menu, per-display
  and per-corner placement, live result list, drag-out copy plus **S / C / Open**
  fallbacks, About dialog.
- LAN phone upload at `http://nottco.local/` (mDNS with port/IP fallback): upload-only
  server, size/count/byte caps, ten-minute idle stop, session temp-folder cleanup.
- Safe dependency refresh: Tauri / tauri-build / Tauri CLI 2.13.1, tokio 1.54.2,
  qrcode 0.15.0, mdns-sd 0.23.0, heifer 1.6.2, pinned CI action patches.
- Docs, ADRs, audits, code notes, PR records, release notes, and third-party notices.

## Open items (explicitly not done)

| Item | Status / next action |
| --- | --- |
| Tagging and GitHub Release | **Not done.** Owner-gated steps are in [09-release.md](09-release.md): tag `v0.1.0`, push the tag, create the GitHub Release, attach the three artifacts plus `SHA256SUMS.txt`, paste [releases/v0.1.0.md](releases/v0.1.0.md). Never force-push/rewrite a published tag. |
| Linux packaging | Not packaged. CI compiles and unit-tests the app on Ubuntu; AppImage / `.deb` and a runtime/drag check remain open. |
| Clean-VM installer test | Open: install, upgrade and uninstall on a fresh Windows VM/user account (audit M9). |
| Real-phone re-test | Not repeated on the updated `mdns-sd` 0.23.0 / `qrcode` 0.15.0 (last owner-confirmed upload: 2026-12-14). |
| Deferred major dependency bumps | After `v0.1.0`: `vite` 8, `walkdir` 3, `dirs` 7, `actions/checkout` 7, `actions/setup-node` 7. |
| Stale local branch | `ci/0020-linux-app` (`6636214`) has unique unmerged Linux CI work from 2026-12-14; delete or revive after owner decision. |

## Where to look

- Release and hashes: [09-release.md](09-release.md)
- Release notes: [releases/v0.1.0.md](releases/v0.1.0.md)
- Dependency-refresh audit: [audits/2026-12-23-dependency-refresh.md](audits/2026-12-23-dependency-refresh.md)
- PR #33 record: [pr/0026-dependency-refresh.md](pr/0026-dependency-refresh.md)
- Testing evidence: [05-testing.md](05-testing.md)
- Security and warning record: [06-security.md](06-security.md)
