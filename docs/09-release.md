# 09 — Release and packaging

This is the honest release record for the desktop app. It covers what is built, what is
still unsigned or untested, and the exact owner-gated steps to publish a tag. It follows
the security and supply-chain rules in `CLAUDE.md`.

## Current status (2026-12-23)

| Platform | Status | Notes |
| --- | --- | --- |
| Windows x64 | Built and merged | Final dependency-refreshed NSIS setup, MSI and standalone exe; merged on `main` at `424b8c9` (PR #33) |
| Linux x64 | Not packaged | CI checks `fmt`, `clippy`, `cargo test` on Ubuntu; AppImage/`.deb` and a runtime check are open |
| Code signing | **Unsigned, accepted (ADR-0013)** | No purchase: ship unsigned, state it plainly, publish SHA256 checksums. Windows SmartScreen warns once on another PC; do not describe any build as signed |
| Clean-machine installer test | Open | Install, upgrade and uninstall on a fresh Windows VM/user account have not been recorded (audit M9) |
| Tagged GitHub Release | Owner-gated, not yet published | Tag `v0.1.0` and attach artifacts only after the owner reviews the final state; no tag or release exists yet |

The dependencies are on `main` via PR #33; the artifacts below were built from the merged
source tree (`424b8c9`, tree `1628d027...`) and `main` CI run #63 passed on that commit.
See [10-final-state.md](10-final-state.md) for the complete final snapshot.

The app version is `0.1.0` in both `app/src-tauri/Cargo.toml` and
`app/src-tauri/tauri.conf.json`. Bump both together before a new tag.

## Build command

From `app/` on Windows with the prerequisites in `app/README.md` (Rust MSVC, Visual Studio
Build Tools, WebView2, Node, npm dependencies installed):

```sh
cd app
npm install
npm run tauri build
```

Tauri builds the Vite page, compiles the Rust release exe with the custom protocol, and
writes the installers under `app/src-tauri/target/release/bundle/`:

- `nsis/Drop Station_0.1.0_x64-setup.exe` — per-user setup (preferred for sharing)
- `msi/Drop Station_0.1.0_x64_en-US.msi` — MSI package
- `../heic-drop-app.exe` — standalone exe (copy/rename to `Drop Station.exe` when hand-off
  needs a single file)

A bare `cargo build --release` is **not** a release build here: it does not turn on
Tauri's custom protocol and serves the dev URL instead. Use `npm run tauri build` or
`npm run tauri build -- --no-bundle` for a release exe.

Local artifacts are copied into `release/` for convenience. That folder is ignored via
`.git/info/exclude` and must never be committed.

`release/Drop Station/` is the ready-to-use portable folder for a local apps folder
(for example dragging into `C:\Apps - ME!`):

- `Drop Station.exe` — standalone release exe
- `README.txt` — version, unsigned notice and checksum reminder
- `LICENSE` and `THIRD_PARTY_NOTICES.md` — attribution carried with the app

`release/SHA256SUMS.txt` lists the hashes of the root artifacts and the portable exe.
The installers at the `release/` root are for sharing with another PC.

## Local build evidence (2026-12-23)

Final Windows build after the safe dependency refresh on top of `main` (`0420de3`). The
release exe was launched and the process stayed alive; the drag-out and About dialog were
last manually exercised on the 2026-12-17 build, and no UI code changed in this pass.

| File | Bytes | SHA256 |
| --- | --- | --- |
| `Drop Station.exe` | 13,947,392 | `14CADDABEB87A0C7179A9CE1B79AA85D673658EA17A346EAB83D70C33B1807D0` |
| `Drop Station_0.1.0_x64-setup.exe` | 3,250,059 | `BDE29CEB51B4DAF26391F309272D756082F2CE1E218315F4898CF25BA2BBE8F6` |
| `Drop Station_0.1.0_x64_en-US.msi` | 4,874,240 | `9F141935332112967C876A09E1460B0927939B9A41D16BFA4F0B78A10F1BFC4C` |

A rebuild after any commit produces different hashes. Record the hashes of the exact
artifacts you attach, not these stale values.

## Checks before sharing a build

Run all of these from a clean tree:

```sh
cd core
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo audit

cd ../app/src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo audit

cd ..
npm run build
npm audit --omit=dev
```

- No secrets, tokens, `HEIC/`, `converted/`, `.env*`, keys or `release/` in `git status`.
- `THIRD_PARTY_NOTICES.md` matches `Cargo.lock` if dependencies changed; every resolved
  crate has a licence expression.
- Security sign-off block from `CLAUDE.md` §9.7 pasted into the PR/release notes.
- `cargo audit` currently has no vulnerabilities and three transitive unmaintained
  warnings (`zbus_names`, `zvariant`, `zvariant_derive`) that are allowed and recorded;
  a new advisory is a stop-and-fix item. The 2026-12-23 Tauri 2.13.1 refresh removed
  the previous transitive `chrono` lock entry.

## How H5 closes without a purchase

Decision: [ADR-0013](adr/0013-unsigned-releases.md). The finding is closed for v1 as
**documented unsigned with checksums**, not by signing:

- release notes and the portable `README.txt` state "unsigned Windows build; SmartScreen
  may warn";
- `release/SHA256SUMS.txt` and the table above publish exact hashes;
- a self-signed certificate was rejected because it only helps after importing the cert
  on each PC and does not stop SmartScreen on other machines;
- later free options (SignPath Foundation for eligible OSS, Microsoft Store) or a paid
  certificate can be adopted under a new ADR if distribution grows.

## Owner release steps

These are commands for the owner; the agent prepares them and does not run commits,
pushes, or tags (ADR-0010, `CLAUDE.md` §3.6). Fill the same unsigned notice and hashes
into `docs/releases/v0.1.0.md` (prepared as the GitHub Release text).

```sh
# 1. After the release PR is reviewed and squash-merged into main:
git switch main
git pull --ff-only

# 2. Confirm the version is 0.1.0 in both files, then build on Windows:
cd app
npm ci
npm run tauri build
cd ..

# 3. Copy artifacts and compute checksums for the release notes:
New-Item -ItemType Directory -Force release | Out-Null
Copy-Item "app/src-tauri/target/release/heic-drop-app.exe" "release/Drop Station.exe" -Force
Copy-Item "app/src-tauri/target/release/bundle/nsis/Drop Station_0.1.0_x64-setup.exe" release/ -Force
Copy-Item "app/src-tauri/target/release/bundle/msi/Drop Station_0.1.0_x64_en-US.msi" release/ -Force
Get-ChildItem release | ForEach-Object {
    "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash, $_.Name
}

# 4. Tag and push the tag (owner-gated; never force-push):
git tag -a v0.1.0 -m "Drop Station v0.1.0"
git push origin v0.1.0

# 5. Create the GitHub Release for v0.1.0 and attach the three artifacts plus SHA256SUMS.
#    Paste docs/releases/v0.1.0.md as the release text: unsigned Windows build,
#    SmartScreen may warn.
```

Verify a download on another PC with:

```powershell
Get-FileHash ".\Drop Station_0.1.0_x64-setup.exe" -Algorithm SHA256
```

Compare it to the release notes; do not run an installer whose hash differs.

## Rollback

- Bad release: edit the GitHub Release to mark it pre-release or delete the release and
  tag, then tell users to uninstall from Windows Settings → Apps. Binaries are not
  overwritten in place.
- Bad installed version: uninstall Drop Station, then install the previous setup exe.
- Never force-push or rewrite a published tag; publish a new patch version instead.

## Privacy and cloud note

Drop Station converts on the local PC and serves the phone page only over the local
network. There is no telemetry, analytics, or third-party upload. The optional tunnel
(Phase 4) is not part of the v1 build and remains deferred pending an owner decision and a
PIN design; do not claim tunnel support in release notes.

## Licence

Drop Station is MIT licensed (see `LICENSE`); third-party crates are attributed in
`THIRD_PARTY_NOTICES.md`.
