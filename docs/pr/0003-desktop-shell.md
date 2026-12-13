# feat: add the desktop shell with menu-driven placement (#3)

**Branch:** `feat/0003-desktop-shell` -> `main`
**Merge method:** squash (message: [0003-desktop-shell.merge.txt](0003-desktop-shell.merge.txt))
**Stacked on:** [0002](0002-phase-1-converter.md); merge that first
**Review round:** 2 (round 1 shipped the 300 × 400 menu; round 2 shrank it to 300 × 210
with a native title-bar menu)

## Summary

- Add `app/`: a Tauri 2 desktop shell around `heic_drop_core::convert_batch`. The page
  never re-implements conversion; it collects paths, calls the command, and draws live
  progress plus the final per-file report.
- Ship the owner-reviewed widget: **300 × 210** borderless, 16 px rounded corners, near
  black with one flat amber accent. No gradients, no terminal monospace, no glow.
- Move Format, Quality, Display, Corner, Save to and Settings into a **native title-bar
  right-click menu**. The body is only the drop target / result list and a two-button
  footer, which is why the window could shrink by 190 px.
- Place the window in **any corner of any connected display**, using the monitor work
  area so the panel clears the Windows taskbar. The choice is remembered in
  `localStorage`, and an unplugged display falls back safely.
- Rename the display name to **Drop Station** (technical names stay `heic-drop`) and
  remove the version label from the title bar.
- Add `docs/08-design.md`: the design direction, the 2026 AI-tell research, the colour
  and radius scale, and the open items.

Not in this PR: native drag-out, and the phone server. ADR-0009 still blocks Phase 2
completion; the fallbacks (`S` reveal, `C` copy, `Open` folder) ship here. CI also does
not build `app/` yet (audit P12); the shell was checked locally with the commands below.

Closes: n/a (Phase 2 slice)

## Type of change

- [x] feat: new capability
- [x] docs
- [ ] fix
- [ ] Breaking change (nothing released yet)

## How it works (short)

1. `npm run tauri dev` starts Vite on port 1420 and the Rust shell.
2. `setup` places the hidden window in the chosen corner of display 1, then shows it.
3. The page restores settings from `localStorage`, re-applies placement with
   `place_window`, and renders the empty drop target.
4. Right-clicking the title bar calls `show_menu` with the page's current state; Rust
   rebuilds a native menu (check marks included) and pops it at the cursor.
5. A dialog or a drag adds paths; the page shows the count and the first few names.
6. Convert calls the `convert` command, which builds `ConvertOptions` and runs
   `convert_batch` on a blocking thread. Every finished file emits `convert-progress`.
7. The final report replaces the live rows with sizes, status tags, and `S`/`C` actions;
   the footer shows the timestamped batch folder and `Open`.

## Decisions and review loop

- Design direction: [docs/08-design.md](../08-design.md). The first pass was a 1990s
  terminal menu; the second was a 300 × 400 widget with seven rows; the owner then asked
  for the rows to move into a right-click menu so the window could get much smaller. This
  is that third pass.
- The menu is **native** (`window.popup_menu`), not HTML: a DOM submenu would be clipped
  by the 300 px webview. Rust owns the menu shape; the page owns the settings and sends
  them on every open.
- ADRs: [0009](../adr/0009-drag-out-required.md) is still the blocking requirement;
  [0004](../adr/0004-output-layout.md) and [0008](../adr/0008-webp-lossless.md) shape the
  output and quality choices.
- Audit: [2026-12-12-phase-2.md](../audits/2026-12-12-phase-2.md). Findings P1-P12.
  P2 (taskbar overlap) was fixed with the work-area change; P1 (drag-out) is the accepted
  blocking gap; P3 (CSP) is deferred; P4 (remember format) is fixed in this round.
- Review: admin pass (window size, permissions, placement, menu ids, security), then
  developer pass (menu rebuild from page state, hidden-show/placement race, path display,
  keyboard handling, stale `lastReport` after input changes).

## Testing

- [x] `cd app && npm run build`: clean, 12 modules, 33.68 kB JS / 6.87 kB CSS
- [x] `cd app/src-tauri && cargo fmt --check`: clean
- [x] `cd app/src-tauri && cargo clippy --all-targets -- -D warnings`: clean
- [x] `cd app && npm audit --omit=dev`: 0 vulnerabilities
- [x] Window: 300 × 210 client at `1604,814`, rounded, borderless, no taskbar overlap
- [x] Native menu: every top item and submenu opens; check marks track Format, Quality,
      Display, Corner, Save mode and Settings
- [x] Placement: display 1 top-left `16,16`; display 3 top-left `-1350,165`,
      top-right `-316,165`, bottom-left `-1350,651`, bottom-right `-316,651`
- [x] Quality change to 90 → footer `JPEG · 90 · 1`
- [x] UI conversion: 2 HEIC -> 2 JPEG (`2026-12-12_1058`), ~4.0 MB each
- [x] Browser preview: no console errors, no horizontal overflow at 300 × 210
- [ ] Windows 125% / 150% scaling: pending
- [ ] Linux launch, native popup, corners and conversion: pending
- [ ] Drag-out: not in this PR (ADR-0009)

## Security audit

```
Security audit - 2026-12-12
Secrets:      gitleaks unavailable locally; manual scan clean
Dependencies: npm audit 0; cargo audit core clean; app 1 allowed warning (chrono, no CVE)
Injection:    no shell string from input; explorer gets one quoted path; textContent only
Auth:         no server in this PR (LAN listener lands in #4)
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
| Q1 | Is bottom-right the right default corner now that all four are offered? | Keep bottom-right as the default; the menu offers the other three |
| Q2 | Accept "Drop Station" as the display name while the crate/binary stay `heic-drop`? | Accept; renaming the crate would touch every import for no user gain |
| Q3 | Should drag-out be the next PR, before phone upload? | The LAN upload is already built and stacked; drag-out should be the next *feature* PR after #4 |

## Risk and rollback

- Risk: **low**. A new window process handles personal photos, but it calls the audited
  engine, never modifies originals, and this PR has no network code.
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
