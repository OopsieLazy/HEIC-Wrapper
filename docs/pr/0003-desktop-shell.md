# feat: add the desktop shell with monitor-aware placement (#3)

**Branch:** `feat/0003-desktop-shell` -> `main`
**Merge method:** squash (message: [0003-desktop-shell.merge.txt](0003-desktop-shell.merge.txt))
**Stacked on:** [0002](0002-phase-1-converter.md); merge that first
**Review round:** 1

## Summary

- Add `app/`: a Tauri 2 desktop shell around `heic_drop_core::convert_batch`. The page
  never re-implements conversion; it collects paths, calls the command, and draws live
  progress plus the final per-file report.
- Ship the owner-reviewed widget: **300 × 400** borderless, 16 px rounded corners, near
  black with one flat amber accent, compact rows and small controls. No gradients, no
  terminal monospace, no glow.
- Open the window in the **bottom-right of a chosen display**, using the monitor work
  area so the panel clears the Windows taskbar. The `Screen` row (click, `←`/`→`, or `M`)
  cycles displays; the choice is remembered in `localStorage`.
- Rename the display name to **Drop Station** (technical names stay `heic-drop`) and
  remove the version label from the title bar.
- Add `docs/08-design.md`: the design direction, the 2026 AI-tell research, the colour
  and radius scale, and the open items.

Not in this PR: native drag-out. ADR-0009 still blocks Phase 2 completion; the fallbacks
(`S` reveal, `C` copy, `Open` folder) ship here. CI also does not build `app/` yet
(audit P12); the shell was checked locally with the commands below.

Closes: n/a (Phase 2 slice)

## Type of change

- [x] feat: new capability
- [x] docs
- [ ] fix
- [ ] Breaking change (nothing released yet)

## How it works (short)

1. `npm run tauri dev` starts Vite on port 1420 and the Rust shell.
2. `setup` places the hidden window bottom-right of display 1, then shows it.
3. The page loads the default output root, restores the saved display, and re-applies
   placement with `place_window`.
4. A dialog or a drag adds paths; the page shows the count and the first few names.
5. Convert calls the `convert` command, which builds `ConvertOptions` and runs
   `convert_batch` on a blocking thread. Every finished file emits `convert-progress`.
6. The final report replaces the live rows with sizes, status tags, and `S`/`C` actions;
   the footer shows the timestamped batch folder and `Open`.

## Decisions and review loop

- Design direction: [docs/08-design.md](../08-design.md). The first pass was a 1990s
  terminal menu; the owner asked for rounder, smaller, non-terminal, so this pass moved
  to a widget with a system sans and 16 px corners while keeping hard colours.
- ADRs: [0009](../adr/0009-drag-out-required.md) is still the blocking requirement;
  [0004](../adr/0004-output-layout.md) and [0008](../adr/0008-webp-lossless.md) shape the
  output and quality rows.
- Audit: [2026-12-12-phase-2.md](../audits/2026-12-12-phase-2.md). Findings P1-P11.
  P2 (taskbar overlap) was found and fixed with the work-area change; P1 (drag-out) is the
  accepted blocking gap; P3 (CSP) and P4 (remember format) are deferred with reasons.
- Review: admin pass (window size, permissions, placement, security), then developer pass
  (event wiring, race between hidden-show and placement, path display, keyboard handling).

## Testing

- [x] `cd app && npm run build`: clean, 12 modules
- [x] `cd app/src-tauri && cargo fmt --check`: clean
- [x] `cd app/src-tauri && cargo clippy --all-targets -- -D warnings`: clean
- [x] `cd app && npm audit --omit=dev`: 0 vulnerabilities
- [x] `cd core && cargo audit`: clean
- [x] `cd app/src-tauri && cargo audit`: 1 allowed warning (chrono, transitive, no CVE)
- [x] Window: 300 × 400 client, rounded, borderless, no taskbar overlap
- [x] Placement: display 1 `1604,624`, display 2 `3524,624`, display 3 `-316,461`
- [x] UI conversion: 1 HEIC -> 1 PNG (`2026-12-12_1018`), 29,870,011 bytes,
      `1 ok · 0 skip · 0 fail`, 34.9 s debug build
- [x] Browser preview: no console errors, no horizontal overflow at 300 × 400
- [ ] Windows 125% / 150% scaling: pending
- [ ] Linux launch, corners and conversion: pending
- [ ] Drag-out: not in this PR (ADR-0009)

## Security audit

```
Security audit - 2026-12-12
Secrets:      gitleaks unavailable locally; manual scan clean
Dependencies: npm audit 0; cargo audit core clean; app 1 allowed warning (chrono, no CVE)
Injection:    no shell string from input; explorer gets one quoted path; textContent only
Auth:         no server yet
DoS:          core caps unchanged (64 MiB, 64 MP, 512 MB); one bad file fails one job
Privacy:      no telemetry, no remote fonts/scripts; logs are names, sizes and counts
Threat model: docs/06-security.md updated only for the display name; CSP deferred to Phase 5
Blocking findings: P1 drag-out (ADR-0009), not a security finding
```

Guardrail files touched: `CLAUDE.md` (git permission wording, display name, calendar) and
`CHANGELOG.md`. The owner must add the `guardrails-reviewed` label.

## Owner questions

| # | Question | Recommendation |
| --- | --- | --- |
| Q1 | Is bottom-right the right default corner, or should it be configurable? | Keep bottom-right; `Screen` already cycles displays |
| Q2 | Accept "Drop Station" as the display name while the crate/binary stay `heic-drop`? | Accept; renaming the crate would touch every import for no user gain |
| Q3 | Should drag-out be the next PR, before the phone upload? | Yes; it closes Phase 2 and ADR-0009 |

## Risk and rollback

- Risk: **low-medium**. A new window process handles personal photos, but it calls the
  audited engine, never modifies originals, and has no network code.
- Data or output impact: new folders under `Desktop\HEIC Converted\`; no repo data, no
  schema, no migration.
- Rollback: revert the squash commit. Already-converted output stays on the Desktop.

## Files

- `app/package.json`, `app/package-lock.json`, `app/vite.config.js`
- `app/index.html`, `app/src/main.js`, `app/src/styles.css`
- `app/src-tauri/{Cargo.toml,Cargo.lock,build.rs,tauri.conf.json}`
- `app/src-tauri/capabilities/default.json`
- `app/src-tauri/src/{main.rs,lib.rs}`
- `app/src-tauri/icons/**`
- `app/README.md`
- `docs/08-design.md`
- `docs/audits/2026-12-12-phase-2.md`, `docs/audits/README.md`
- `docs/pr/0003-desktop-shell.md`, `docs/pr/0003-desktop-shell.merge.txt`
- `README.md`, `docs/README.md`, `docs/02-roadmap.md`, `docs/04-how-it-works.md`,
  `docs/05-testing.md`, `CHANGELOG.md`
