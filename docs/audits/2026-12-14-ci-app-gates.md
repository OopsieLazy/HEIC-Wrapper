# 2026-12-14 — CI app and frontend gates

**Branch:** `ci/0013-app-gates`
**Addresses:** audit H3 (`docs/audits/2026-12-14-full-build.md`).

## What changed

`.github/workflows/ci.yml` only formatting/clippy/testing `core/`. It now also:

- runs `cargo audit` in `app/src-tauri`;
- adds an `app` job on `windows-latest`: `cargo fmt --check`, `cargo clippy --all-targets
  -- -D warnings`, `cargo test` in `app/src-tauri`;
- adds a `frontend` job on `ubuntu-latest`: `npm ci`, `npm run build`, `npm audit
  --omit=dev` in `app/`.

All new actions are pinned to full commit SHAs, and the rust cache is scoped to
`app/src-tauri`.

## Verification

- YAML inspected for correct job/step indentation; the workflow runs on the PR itself.
- Local equivalents already passed on 2026-12-14: app fmt/clippy/test, `cargo audit`
  (allowed `chrono` warning), `npm ci`, `npm run build`, `npm audit --omit=dev`.
- Guardrail gate: this PR changes `.github/workflows/ci.yml`, so the owner must add the
  `guardrails-reviewed` label before it can merge.

## Findings

1. **Linux app build remains untested in CI.** The app job runs on Windows only;
   compiling Tauri on Ubuntu needs extra system packages and Linux is still Phase 5.
2. **`actions/setup-node` pinned to v4.4.0 SHA** (`49933ea...`), matching the repository's
   pin-third-party-actions rule.

## Not done

- No frontend unit test runner; there are still no JS tests to run.
- No `cargo-deny` licence scan yet.
