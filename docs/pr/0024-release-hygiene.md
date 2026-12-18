# docs: record release steps, licence notices and open-item status

**Branch:** `docs/0024-release-hygiene` -> `main`
**Merge method:** squash (message: [0024-release-hygiene.merge.txt](0024-release-hygiene.merge.txt))
**Review round:** 1

## Summary

- Add `THIRD_PARTY_NOTICES.md`: 548 resolved crates with versions, licence expressions
  and repositories generated from `cargo metadata`; no crate lacks a licence.
- Add `docs/09-release.md`: Windows build command, local 2026-12-17 artifact hashes,
  unsigned/SmartScreen statement, pre-share checks, owner-gated tag/publish commands,
  rollback and privacy note.
- Refresh status docs (overview, roadmap, security, implementation, README): mark drag-out
  verified on Windows, optional tunnel deferred for v1, Phase 5 Windows/About done but
  Linux packaging + clean-VM + signing open, and list all four transitive `cargo audit`
  unmaintained warnings with no vulnerabilities.

## Why

Addresses audit L2 (notices/licence inventory), H5 (closed as accepted unsigned build
with published checksums under ADR-0013), M10 (explicit deferral), and stale status
documentation after the 2026-12-14/17 hardening passes.

## Testing

- [x] `cargo metadata --locked --format-version 1` (`core`, `app/src-tauri`): 548 external
      crates; missing-licence check empty.
- [x] `npm run tauri build` (`app`): MSI + NSIS + release exe built.
- [x] Core/app fmt, clippy, tests, audits; frontend build + npm audit.
- [x] Release exe launched; About dialog and native menu verified; drag-out verified on
      the same source tree.
- [ ] Code signing, clean-VM installer test and Linux packaging remain owner/open items.

## Security audit

```
Security audit - 2026-12-17 (release hygiene)
Secrets:      no secrets added; release/ remains ignored; no personal photos/paths
Dependencies: no new dependencies; THIRD_PARTY_NOTICES.md generated for 548 crates;
              cargo audit 0 vulnerabilities, 4 transitive unmaintained warnings allowed
Injection:    no code runtime changes in this docs/notices pass
Auth:         no server change
DoS:          no runtime change
Privacy:      release doc states no telemetry/local conversion and tunnel deferred
Threat model: docs/06-security.md updated with current warning list + licence inventory
Blocking findings: none; H5 closed as documented unsigned release with SHA256
              checksums (ADR-0013), no cert purchase, no signed claim
```

Guardrail files touched: none.

## Risk and rollback

- Risk: **low** — documentation and generated notices only (local artifacts ignored).
  Rollback: revert the commit.
