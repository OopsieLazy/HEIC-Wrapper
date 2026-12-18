# ADR-0013 — Ship Windows builds unsigned with published SHA256 checksums

- **Status:** Accepted (2026-12-17)
- **Deciders:** owner
- **Closes:** audit H5 (`docs/audits/2026-12-14-full-build.md`) as an accepted risk for v1

## Context

The Windows exe, MSI and NSIS setup are unsigned. On another PC Windows SmartScreen shows
a warning ("Windows protected your PC" / unknown publisher) until the app builds
reputation or the publisher is trusted. H5 asked to either buy a code-signing
certificate or clearly state the build is unsigned and publish checksums.

The owner wants to close H5 without purchasing a certificate. There are three realistic
free routes:

| Route | Cost | What it actually changes |
| --- | --- | --- |
| State unsigned + publish SHA256 | free | No SmartScreen change; users verify the hash and click "More info → Run anyway" once |
| Self-signed certificate (`New-SelfSignedCertificate` + `signtool`) | free | Shows a signature locally **only after the user imports the certificate**; other PCs still show Unknown Publisher, and SmartScreen still warns. Looks more official than it is |
| Free OSS / Store signing (for example SignPath Foundation, Microsoft Store) | free, but account + review + CI/packaging work | Can earn real trust; not immediate, not guaranteed, and adds a third-party dependency to release flow |

A paid OV/EV certificate or Azure Trusted Signing removes the warning fastest, but that
is a purchase the owner declined for this personal tool.

## Decision

1. **Do not purchase a certificate for v1.** Ship the Windows artifacts **unsigned** and
   say so plainly in the download/release notes. Never call the build "signed".
2. **Do not self-sign with a locally generated certificate.** It does not create trust on
   other people's PCs, and calling it signed would mislead.
3. Publish **SHA256 checksums** next to every artifact (`SHA256SUMS.txt`, release notes
   and `docs/09-release.md`). A recipient can compare `Get-FileHash` before running.
4. Prepare a drag-and-drop portable folder (`release/Drop Station/`) containing the
   standalone exe plus `LICENSE` and `THIRD_PARTY_NOTICES.md`; installers remain at the
   release root for sharing.
5. If distribution grows past personal use, revisit free OSS signing (SignPath
   Foundation / Microsoft Store) or a paid certificate under a new ADR. Until then H5 is
   closed as **accepted / documented unsigned**, not as "signed".

## Consequences

**Good**

- No purchase, no account, no external release dependency.
- Users have a deterministic way to check the exact bits they run.
- The release is honest: one SmartScreen "Run anyway" on first launch is expected and
  documented.

**Bad**

- SmartScreen still warns on other PCs; that is a trust/reputation cost, not a bug.
- A user who ignores the checksum could run a tampered copy; publishing hashes and
  keeping GitHub Releases as the single source mitigates this.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Buy OV/EV or Azure Trusted Signing now | owner declined the purchase for v1 |
| Self-signed cert presented as "signed" | false sense of trust; still warns elsewhere |
| Hide the warning / call build signed | violates the security/audit rule and H5 wording |
| SignPath Foundation / Microsoft Store | possible later free routes, but need accounts/approval/packaging; not required for v1 |
