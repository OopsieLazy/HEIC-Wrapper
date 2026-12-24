# Audits

One file per pass: `YYYY-MM-DD-<pass>.md`.

An audit is not a summary. It is an adversarial read of the work with the question:
*what will break, what is missing, what did we pretend to know?* Findings are classified
and either fixed in the pass or explicitly deferred with a reason.

| File | Scope |
| --- | --- |
| [2026-12-10-phase-0](2026-12-10-phase-0.md) | Docs, decisions, repo scaffold |
| [2026-12-10-phase-1](2026-12-10-phase-1.md) | Converter, corpus run, security fixes |
| [2026-12-11-process](2026-12-11-process.md) | GitHub Flow, CI, templates, guardrails |
| [2026-12-12-phase-2](2026-12-12-phase-2.md) | Desktop shell, monitor placement, security sign-off |
| [2026-12-12-phase-3-lan](2026-12-12-phase-3-lan.md) | Phone server, upload validation, token, temp cleanup |
| [2026-12-12-phase-3-friendly-url](2026-12-12-phase-3-friendly-url.md) | mDNS name, open upload-only model, run caps |
| [2026-12-13-release-build](2026-12-13-release-build.md) | Idle stop, temp cleanup, icon, unsigned release bundle |
| [2026-12-14-stable-rust](2026-12-14-stable-rust.md) | Current-stable Rust deprecations and Clippy lint |
| [2026-12-14-full-build](2026-12-14-full-build.md) | Full build audit, findings H1–H5/M1–M10/L1–L8 |
| [2026-12-14-csp-headers](2026-12-14-csp-headers.md) | Desktop CSP and phone security headers |
| [2026-12-14-ci-app-gates](2026-12-14-ci-app-gates.md) | CI checks app crate + frontend and audits |
| [2026-12-14-lan-hardening](2026-12-14-lan-hardening.md) | Upload concurrency/cap reservations + server tests |
| [2026-12-14-path-validation](2026-12-14-path-validation.md) | File-manager path validation + monitor fallback |
| [2026-12-14-single-instance](2026-12-14-single-instance.md) | Single-instance guard |
| [2026-12-14-firewall-hint](2026-12-14-firewall-hint.md) | Windows Firewall hint in phone sheet |
| [2026-12-14-icon-scale](2026-12-14-icon-scale.md) | Taskbar icon uniform scale |
| [2026-12-14-prompt-mark](2026-12-14-prompt-mark.md) | Triangle mark in app prompt |
| [2026-12-14-linux-app-ci](2026-12-14-linux-app-ci.md) | Ubuntu app CI job |
| [2026-12-17-drag-out](2026-12-17-drag-out.md) | Native drag-out command + row gesture, Windows drop verified |
| [2026-12-17-lan-cleanup](2026-12-17-lan-cleanup.md) | Remove every session phone upload run folder on exit |
| [2026-12-17-about-menu](2026-12-17-about-menu.md) | About Drop Station version dialog in native menu |
| [2026-12-17-release-hygiene](2026-12-17-release-hygiene.md) | Notices, release doc, unsigned note, open-item status |
| [2026-12-17-stable-rust-1-100](2026-12-17-stable-rust-1-100.md) | CI Clippy failure on Rust 1.100 `fetch_update` deprecation |
| [2026-12-23-dependency-refresh](2026-12-23-dependency-refresh.md) | Safe Dependabot consolidation, major deferrals, final v0.1.0 build |
