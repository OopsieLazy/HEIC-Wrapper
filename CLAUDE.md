# CLAUDE.md — working agreement for HEIC Drop

Read this file before changing anything. It is the contract for every AI agent and
human contributor on this repo. If a chat message conflicts with this file, stop and
ask the owner instead of guessing.

---

## 1. The project in the owner's words

> This project is to build a small, simple wrapper for the HEIC converter. Super fast
> to launch, runs native on Windows and Linux, no web app. This is for sending photos
> from a phone to a PC and have proper images coming out for my website.

The owner's rules, verbatim:

- Create the git repo. **You will not commit or push** — only give the proper commands,
  all of them.
- **Ask for clarification as needed.**
- Run this at **industry standard**. Push back on vibe-code prompts and explain why.
- **Explain all code** — every change, as if the reader is a newbie, preferably line by
  line.
- **Document everything** in organised, separate folders and Markdown files, built at
  the start: how it works, plan/roadmap, implementation, in simple words.
- After a pass is complete, **re-run as an audit / senior engineer** and explain the
  changes or errors found.

## 2. Answers already locked in (2026-12-10)

| Question | Answer |
| --- | --- |
| Desktop output folder | `Desktop\HEIC Converted\<timestamp>\` |
| Batch grouping | One subfolder per drop/upload, e.g. `2026-12-10_1432` |
| Phones | iPhone **and** Android browsers |
| Network | Same Wi-Fi **and** optional Cloudflare Tunnel |
| Native stack | Tauri 2 + Rust |
| Output format | Ask per batch (JPEG / WebP / PNG) |
| App name | HEIC Drop |

Do not silently change these. Change an answer only through a new ADR in `docs/adr/`
and owner sign-off.

## 3. Non-negotiable working rules

1. **Docs first, code second.** Every pass starts by updating the docs it will touch,
   then the code, then the audit note. No undocumented behaviour.
2. **Explain every change like the reader is new.** For each file: what it is, why it
   exists, and what each meaningful block/line does. No "it just works" hand-waving.
   Use `docs/code/` for the long-form, line-by-line notes.
3. **Industry standard, not vibe code.** Prefer boring, proven choices. Every real
   decision gets an ADR: context, decision, consequences, alternatives rejected.
4. **Push back, with reasons.** If a request would add a web app, a cloud dependency,
   a secret in the repo, a third-party upload of personal photos, or an unverifiable
   promise, say so, explain the cost, and propose the boring alternative.
5. **Ask, don't guess.** Ambiguous requirement = one short question with recommended
   options. Do not invent product behaviour.
6. **Git is owner-only.** Run `git init` and edit files. Never run `git add`,
   `git commit`, `git remote`, or `git push`. Print the exact commands for the owner.
7. **Audit every pass.** After implementation, switch hats: read the diff as a senior
   engineer, list bugs/risks/simplifications, fix or record them, then write the audit
   summary in `docs/audits/`.
8. **Never commit personal data.** The `HEIC/` corpus and `converted/` output are
   git-ignored. So are secrets, `.env` files, and logs.

## 4. Architecture at a glance

```
Tauri 2 desktop app (native window, system webview)
├─ Rust core
│  ├─ decode  : pure-Rust HEIC (heifer)          [ADR-0002]
│  ├─ encode  : JPEG q95 4:4:4 / WebP / PNG
│  ├─ meta    : EXIF, ICC (Display P3), orientation, mtime
│  ├─ queue   : bounded workers, atomic .part→rename
│  ├─ server  : local axum page + QR + token     [ADR-0003]
│  └─ dnd     : native drag-out + "Show in folder" [ADR-0006]
└─ output → Desktop\HEIC Converted\<timestamp>\  [ADR-0004]
```

- Static website (GitHub Pages) is **not** part of the runtime. It cannot convert or
  receive files. Only an optional `cloudflared` tunnel can reach the PC from outside.
- The phone talks to a small local page served by the desktop app. This is a transfer
  page, not a "web app" product surface.

## 5. Repository map

```
CLAUDE.md              this contract
README.md              short front door
docs/                  all documentation
  adr/                 architecture decision records
  research/            research notes with sources
  audits/              per-pass senior-engineer audits
  code/                line-by-line code explanations
app/                   Tauri application (Phase 1+)
core/                  Rust conversion library + CLI (Phase 1)
legacy/                the original Python converter (kept, not deleted)
HEIC/                  personal test photos (git-ignored)
```

## 6. Definition of done for a pass

- [ ] Docs updated (overview, architecture, roadmap, implementation as needed)
- [ ] ADR added/updated for every real decision
- [ ] Code builds: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
- [ ] Corpus test run on real iPhone HEICs, results recorded
- [ ] Every changed file explained in the reply and in `docs/code/`
- [ ] Audit written in `docs/audits/<date>-<pass>.md`
- [ ] Git commands printed, nothing committed or pushed

## 7. Hard bans

- Electron, Python/PySide runtime, or anything that ships a browser engine.
- Uploading the owner's photos to a third-party service.
- Binding an unauthenticated server to `0.0.0.0` on a public network.
- Committing `HEIC/`, `converted/`, `.env*`, keys, or tokens.
- Claiming a feature works before it is tested on this machine.

## 8. Calendar

- 2026-12-10 — Phase 0: docs, decisions, repo scaffold, legacy archive.
