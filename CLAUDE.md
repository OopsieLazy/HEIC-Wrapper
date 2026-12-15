# CLAUDE.md — working agreement for Drop Station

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
| App name | Drop Station (display); crate, binary and bundle id stay `heic-drop` |
| Licence | MIT (`LICENSE`) |
| Desktop results UI | Scrollable list; drag a row to the Desktop or a folder to copy it there |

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
6. **Git is owner-gated.** The agent edits files and prepares the PR. It runs
   `git add`, `git commit` and `git push` **only after the owner explicitly asks for
   commits in that session**. It never merges, never force-pushes, and never rewrites
   pushed history. Work on a `type/NNNN-slug` branch, never straight on `main`. The owner
   squash-merges after review.
7. **Audit every pass.** After implementation, switch hats: read the diff as a senior
   engineer, list bugs/risks/simplifications, fix or record them, then write the audit
   summary in `docs/audits/`.
8. **Never commit personal data.** The `HEIC/` corpus and `converted/` output are
   git-ignored. So are secrets, `.env` files, and logs.
9. **Security audit after every PR — blocking.** No PR is mergeable until the
   security checklist in §9 passes and the result is written into the PR. Security is
   the top concern: no secret leaks, no injection, no way to break into the app.
10. **One branch, one concern, one PR.** Fill the PR template, link the ADR and the
    audit, and keep the PR small enough to review in one sitting. CI must be green.
    The owner approves and squash-merges (ADR-0010).

## 4. Architecture at a glance

```
Tauri 2 desktop app (native window, system webview)
├─ Rust core
│  ├─ decode  : pure-Rust HEIC (heifer)          [ADR-0002]
│  ├─ encode  : JPEG q95 4:4:4 / WebP / PNG
│  ├─ meta    : EXIF, ICC (Display P3), orientation, mtime
│  ├─ queue   : bounded workers, atomic .part→rename
│  ├─ server  : local axum page + mDNS + QR      [ADR-0003/0011]
│  └─ dnd     : scrollable results list, drag rows to Desktop/folder [ADR-0006]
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
CONTRIBUTING.md        how a change gets from a branch to main
SECURITY.md            how to report a problem, and the design commitments
CHANGELOG.md           what changed, newest first
LICENSE                MIT, copyright 2026 znott
.github/               PR/issue templates, CODEOWNERS, CI and guardrail workflows
docs/                  all documentation
  adr/                 architecture decision records
  research/            research notes with sources
  audits/              per-pass senior-engineer audits
  code/                line-by-line code explanations
  pr/                  one record per PR, plus its squash message
app/                   Tauri application (Phase 2)
core/                  Rust conversion library + CLI (Phase 1)
legacy/                the original Python converter (kept, not deleted)
HEIC/                  personal test photos (git-ignored)
```

## 6. Definition of done for a pass

- [ ] Docs updated (overview, architecture, roadmap, implementation as needed)
- [ ] ADR added/updated for every real decision
- [ ] Code builds: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- [ ] `cargo audit` and `gitleaks` clean
- [ ] Corpus test run on real iPhone HEICs, results recorded
- [ ] Every changed file explained in the reply and in `docs/code/`
- [ ] Audit written in `docs/audits/<date>-<pass>.md`
- [ ] PR record written in `docs/pr/NNNN-<slug>.md`, with its `.merge.txt`
- [ ] PR template filled; security sign-off pasted into it
- [ ] CI green: format, clippy, tests, audit, secrets, PR title, guardrails
- [ ] Branch pushed when the owner asked; PR opened by the owner

## 7. Hard bans

- Electron, Python/PySide runtime, or anything that ships a browser engine.
- Uploading the owner's photos to a third-party service.
- Binding an unauthenticated server to `0.0.0.0` on a public network.
- Committing `HEIC/`, `converted/`, `.env*`, keys, or tokens.
- Claiming a feature works before it is tested on this machine.

## 8. Calendar

- 2026-12-10 — Phase 0: docs, decisions, repo scaffold, legacy archive.
- 2026-12-10 — Phase 1: `core/` converter, corpus run, licence, security rules.
- 2026-12-11 — Process: GitHub Flow, PR/issue templates, CI, guardrails, `docs/pr/`,
  and the owner's code voice written into §11.
- 2026-12-12 — Phase 2 shell: 300 × 400 widget, monitor-corner placement, owner review,
  display name changed to **Drop Station**.

## 9. Security audit — required after every PR

Security is the highest priority. A PR is **not mergeable** until every box below is
checked and the result is pasted into the PR description. If a finding cannot be fixed
in the PR, the PR is blocked and an ADR records the risk and the owner's decision.

### 9.1 Secrets

- [ ] `gitleaks detect --no-git` (or `git secrets --scan`) is clean.
- [ ] `git diff` contains no tokens, keys, passwords, cookies, `.env` files, or private
      URLs.
- [ ] `.gitignore` still covers `HEIC/`, `converted/`, `.env*`, `*.pem`, `*.key`.
- [ ] No secret is echoed into logs, error messages, or the UI.

### 9.2 Dependencies and supply chain

- [ ] `cargo audit` is clean, or every advisory is explained.
- [ ] `npm audit --omit=dev` is clean (frontend).
- [ ] Every new crate/npm package is justified: purpose, licence, maintainer, last
      release, download count. No abandoned or unknown packages.
- [ ] `Cargo.lock` / `package-lock.json` is committed and reviewed.
- [ ] No install script or build script runs network code without review.

### 9.3 Injection

- [ ] No `Command::new` / `exec` built from user input. If a process is unavoidable,
      pass an argument vector, never a shell string.
- [ ] All user-controlled text is escaped before HTML. No `innerHTML`, no `dangerouslySetInnerHTML`,
      no string-built SQL (there is no SQL, and it stays that way).
- [ ] No user input is written into HTTP headers (header injection).
- [ ] No `eval`, no `Function`, no dynamic `import()` of a user string.
- [ ] Uploaded filenames are sanitised; `..`, absolute paths, NULs, and Windows
      reserved names are rejected or neutralised.
- [ ] Every filesystem write is confined to the batch directory (canonicalise, then
      check the prefix).

### 9.4 Authentication and access (when the server exists)

- [ ] The server is upload-only: no route returns file bytes, no directory listing,
      no shell, no client-chosen path.
- [ ] Open LAN uploads are accepted only with compensating caps; if a token or PIN is
      used, it is at least 128 bits and expires.
- [ ] Tokens and PINs are rotated per session and invalidated on stop.
- [ ] An unknown address returns `404`, not a hint.
- [ ] Rate limits and per-session file/byte caps are enforced **before** decode.
- [ ] Server binds only while the receiver is on; tunnel mode is off by default and
      requires a PIN.

### 9.5 Denial of service and memory

- [ ] `max_file_bytes`, `max_pixels`, `max_memory_bytes`, and file-count caps are set
      and tested.
- [ ] The decoder is pure Rust with `#![forbid(unsafe_code)]`; any `unsafe` is reviewed
      line by line and documented.
- [ ] A corrupt or hostile file fails one job, never the whole process.

### 9.6 Logging and privacy

- [ ] Logs contain counts and error codes only: no tokens, no file contents, no GPS,
      no full paths that leak a username.
- [ ] No telemetry, analytics, or remote logging.
- [ ] The privacy statement in `docs/06-security.md` still matches the code.

### 9.7 Sign-off block (copy into the PR)

```
Security audit — <date>
Secrets:      gitleaks clean / exception: ...
Dependencies: cargo audit clean / exception: ...
Injection:    no shell, HTML escaped, paths confined
Auth:         upload-only, mDNS name, run caps on (or "no server yet")
DoS:          file/pixel/memory caps tested
Privacy:      no telemetry, logs clean
Threat model: docs/06-security.md updated? yes/no
Blocking findings: none / list
```

## 10. Interface rules (owner requirements)

- The desktop app shows converted files in a **list with a scroll bar**.
- A row can be **dragged out** of the list onto the Desktop or into a folder; that
  action copies the file there ("downloaded").
- Drag-out must not be the only way to save: **Show in folder**, **Open folder**, and
  **Copy path** always exist. A platform that cannot drag still works.
- The phone page stays a single upload form. It does not become a second product.

## 11. Code style (the owner's voice)

The owner's reference is their own FastAPI + SQLite "bookshelf" app (2026-12-11).
Use it for **voice and shape**, not for architecture: it uses `GET` for writes and one
shared SQLite connection per request, which we do not copy.

What that code does, and what we mirror:

- **Plain, direct names.** `add_book`, `fetch_book`, `seed_dewie`, `close_func`. The
  name says what it does; no abbreviations that need a decoder ring.
- **Small methods, one job each.** `Database` has `create_table`, `add_book`,
  `delete_book`, `fetch_*`, `seed_dewie`, `close_func`. Keep that granularity.
- **Constants at the top, clearly named.** The Python uses `_book_table_`,
  `_images_table_`. In Rust use `const`/`static` with a short doc comment.
- **Section banners and honest markers.** The owner writes `# ---- Section ---- #`,
  `# Add Section Later If Needed #`, and `# NEEDS REPAIRS --> ... #`. Keep that habit:
  a banner before a group, a `TODO(owner):` or `FIXME:` when something is unfinished.
  Never hide a gap.
- **Comments explain intent.** Short, first-person where it helps ("we add the author
  first, then the book"). No essay docstrings.
- **Explicit over clever.** A plain loop or `if` beats a clever iterator chain when the
  plain version is easier to read.
- **Spacing that breathes.** A blank line between methods and between logical blocks.

Rust translation, same voice:

- `snake_case` functions, `CamelCase` types, `SCREAMING_SNAKE_CASE` constants.
- `Result` + `?` instead of exceptions; every error says what failed and where.
- No `unwrap()` on file or network input. `expect()` only for proven invariants.
- Comments say **why**; the line-by-line "what" lives in the reply and `docs/code/`.
- Do not rename the owner's spelling in `legacy/` (for example `dewie`). In new code,
  use the correct spelling, and note the old one when it helps.
- If the owner supplies another public repo as a style reference, match its formatting
  and naming in the next pass. Until then, this section is the reference.

## 12. Pull request workflow

One concern per branch and PR. The full rule is ADR-0010; this is the checklist.

1. **Branch from `main`:** `type/NNNN-slug`, for example
   `feat/0002-phase-1-converter`. Types: `feat`, `fix`, `docs`, `chore`, `refactor`,
   `test`, `ci`.
2. **Docs and ADR first.** Update the docs the change touches, and add an ADR for any
   decision that would be expensive to reverse.
3. **Implement, then audit.** Run the checks, write `docs/audits/<date>-<pass>.md`, and
   fix or record every finding.
4. **Fill the PR record:** `docs/pr/NNNN-<slug>.md` and its `.merge.txt` (the exact
   squash message). Fill `.github/pull_request_template.md` in the PR body.
5. **Open the PR.** The title is a Conventional Commit; the `PR title` check enforces
   it. CI must be green on Ubuntu and Windows.
6. **Owner gate.** The owner reads the risk table, approves, and squash-merges. If the
   PR touches a guardrail file, the owner adds the `guardrails-reviewed` label first.
7. **After merge:** delete the branch, update `CHANGELOG.md` `Unreleased`, and record
   the merge in the audit log.

The agent prepares every command and runs `git add`, `git commit` and `git push` only
when the owner asks for them in that session. It never merges and never force-pushes;
the owner squash-merges.
