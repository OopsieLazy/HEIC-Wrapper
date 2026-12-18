# 09 — Release and packaging

This is the honest release record for the desktop app. It covers what is built, what is
still unsigned or untested, and the exact owner-gated steps to publish a tag. It follows
the security and supply-chain rules in `CLAUDE.md`.

## Current status (2026-12-17)

| Platform | Status | Notes |
| --- | --- | --- |
| Windows x64 | Built locally | NSIS setup, MSI and standalone exe produced by `npm run tauri build` |
| Linux x64 | Not packaged | CI checks `fmt`, `clippy`, `cargo test` on Ubuntu; AppImage/`.deb` and a runtime check are open |
| Code signing | **Unsigned, accepted (ADR-0013)** | No purchase: ship unsigned, state it plainly, publish SHA256 checksums. Windows SmartScreen warns once on another PC; do not describe any build as signed |
| Clean-machine installer test | Open | Install, upgrade and uninstall on a fresh Windows VM/user account have not been recorded (audit M9) |
| Tagged GitHub Release | Owner-gated | Tag `v0.1.0` and attach artifacts only after the owner reviews the PR and signs off |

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

## Local build evidence (2026-12-17)

Built after the drag-out, temp-cleanup and About menu passes; the release exe was launched
and the About dialog plus drag-out copy were verified manually.

| File | Bytes | SHA256 |
| --- | --- | --- |
| `Drop Station.exe` | 14,533,632 | `7B8E65C1CF30BE5897DC6ACBBCC9C29FD258B77A82E48FFDF1B1F9337AE6F79F` |
| `Drop Station_0.1.0_x64-setup.exe` | 3,332,163 | `4129FCC95D7BB14F1AC2C9A1B0AE2D3CD7B23B2936F73BD2C8B25A18E70EBC3A` |
| `Drop Station_0.1.0_x64_en-US.msi` | 5,054,464 | `38D28D66A6DB8B700757EE91364DD474FA293686651BFA10F69F38A011873697` |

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
- `cargo audit` currently has no vulnerabilities and four transitive unmaintained warnings
  (`chrono`, `zbus_names`, `zvariant`, `zvariant_derive`) that are allowed and recorded;
  a new advisory is a stop-and-fix item.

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
