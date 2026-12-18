# 2026-12-17 — Release hygiene, licences and open-item status

**Branch:** `docs/0024-release-hygiene`
**Addresses:** audit L2 (`THIRD_PARTY_NOTICES.md`/licence scan), H5 partially (local
installer artifacts + explicit unsigned/signing decision + owner tag steps), M10
(optional tunnel marked deferred for v1), and stale status docs after the 2026-12-14/17
passes.

## What changed

- `THIRD_PARTY_NOTICES.md` (new): generated from `cargo metadata --locked --format-version
  1` for `core/` and `app/src-tauri/`. Lists all **548** resolved external crates with
  exact version, published licence expression and repository. Every resolved crate has a
  licence expression (no missing/unknown).
- `docs/09-release.md` (new): current packaging status, Windows build command, warning
  that bare `cargo build --release` is not a release build here, local artifact sizes and
  SHA256 values (2026-12-17), unsigned/SmartScreen statement, checks to run, owner-gated
  tag/publish steps, rollback, privacy note and licence pointer.
- Status docs refreshed:
  - `docs/00-overview.md`: current status 2026-12-17, including drag-out Windows
    verification, owner-confirmed real-phone upload, deferred optional tunnel and open
    Linux/drop/clean-VM items.
  - `docs/02-roadmap.md`: Phase 2/3 statuses updated; Phase 4 explicitly deferred for v1
    pending owner decision + PIN design + a real cloudflared test; Phase 5 checklist
    records Windows installers/About done and Linux/clean-VM/signing open.
  - `docs/06-security.md`: supply-chain warnings now list all four transitive
    unmaintained advisories (`chrono`, `zbus_names`, `zvariant`, `zvariant_derive`), no
    vulnerabilities; licence attribution noted and `cargo-deny` absence recorded.
  - `docs/03-implementation.md`: dependency/rule note references notices and release doc.
  - `README.md`: index link to `docs/09-release.md` and third-party notices pointer.
- `docs/adr/0013-unsigned-releases.md` (new) and `docs/releases/v0.1.0.md` (new): record
  the owner decision to ship unsigned with published SHA256 checksums, explain why a
  self-signed cert does not close the other-PC warning convincingly, and prepare the
  GitHub Release text with the current artifact hashes.
- Local `release/` folder refreshed from the full Windows build (ignored by
  `.git/info/exclude`, not committed): root installers/exe, `SHA256SUMS.txt`,
  `RELEASE_NOTES.md`, and portable `release/Drop Station/` containing `Drop Station.exe`,
  `README.txt`, `LICENSE` and `THIRD_PARTY_NOTICES.md`.

## Verification

- `cargo metadata --locked --format-version 1` for both crates: 548 external crates in
  the combined graph; missing-licence check printed none.
- `npm run tauri build` (`app`): passed; produced MSI + NSIS bundles and release exe.
- Local `release/` hashes (2026-12-17):

| File | Bytes | SHA256 |
| --- | --- | --- |
| `Drop Station.exe` | 14,533,632 | `7B8E65C1CF30BE5897DC6ACBBCC9C29FD258B77A82E48FFDF1B1F9337AE6F79F` |
| `Drop Station_0.1.0_x64-setup.exe` | 3,332,163 | `4129FCC95D7BB14F1AC2C9A1B0AE2D3CD7B23B2936F73BD2C8B25A18E70EBC3A` |
| `Drop Station_0.1.0_x64_en-US.msi` | 5,054,464 | `38D28D66A6DB8B700757EE91364DD474FA293686651BFA10F69F38A011873697` |

- Release exe launched; native menu showed About item and opened the version dialog;
  drag-out had already been verified on the same source tree before the final bundle.
- Core gates: fmt/clippy/tests (17+1 ignored corpus)/`cargo audit` clean. App gates:
  fmt/clippy/tests (15 passed)/`cargo audit` 4 allowed transitive warnings, 0
  vulnerabilities. Frontend: `npm run build`, `npm audit --omit=dev` 0 vulnerabilities.

## Findings / remaining open items

1. **H5 closed without purchase by ADR-0013.** The owner chose to ship unsigned rather
   than buy a certificate. The build is explicitly labelled unsigned, SHA256 checksums are
   published (`release/SHA256SUMS.txt`, `docs/09-release.md`,
   `docs/releases/v0.1.0.md`), and a portable `release/Drop Station/` folder carries the
   exe, licence and notices. Self-signing was rejected because it does not stop
   SmartScreen on other PCs. Do not describe the build as signed.
2. **No GitHub release/tag was created.** Tag/push/PR merges are owner-gated per
   `CLAUDE.md`; exact commands are in `docs/09-release.md`.
3. **Clean-machine install/upgrade/uninstall test (M9) is still open.** Local build
   success and launched exe are not a clean-VM installer test.
4. **Linux packaging/runtime (M8) is still open.** CI compiles/tests the app crate on
   Ubuntu, but no AppImage/.deb or real Linux drag/round-corner check was run here.
5. **Optional Cloudflare Tunnel (M10) is deferred for v1**, not claimed supported.
   Requires owner decision, PIN design, and real cloudflared test; no tunnel code added.
6. **Licence file is a generated attribution table, not legal advice.** `cargo-deny`
   and `gitleaks` are not installed on this machine; notices were generated from Cargo
   metadata and secrets remain a manual scan. Install those tools before a public
   release.
7. **Hashes change on rebuild.** The hashes above describe the 2026-12-17 local build
   only; recompute for attached release artifacts as documented. The portable folder exe
   was launched from `release/Drop Station/` and closed cleanly; its SHA256 matches the
   root standalone exe.

## Not done

- No code signing certificate purchase; owner decision.
- No Linux artifact build on Windows (cannot produce/verify AppImage/.deb here).
- No tunnel implementation; deferred.
