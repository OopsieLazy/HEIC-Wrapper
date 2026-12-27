# Documentation index

Read in this order the first time. Each file is written in plain words.

**Current phase:** Phase 1 complete (conversion engine + CLI). **v0.1.0 is merged on
`main`** (`424b8c9`, PR #33): the 300 × 210 desktop widget, native menu, drag-out and
phone upload are built, the final Windows artifacts are verified, and CI is green.
The tag/GitHub Release, Linux packaging, clean-VM install and a real-phone re-test on
the refreshed `mdns-sd`/`qrcode` versions remain open. See
[10-final-state.md](10-final-state.md) for the final hand-off snapshot and
[02-roadmap.md](02-roadmap.md) for the phase history.

| # | File | Purpose |
| --- | --- | --- |
| 00 | [overview](00-overview.md) | Problem, goals, non-goals, success tests |
| 01 | [architecture](01-architecture.md) | Components, data flows, boundaries |
| 02 | [roadmap](02-roadmap.md) | Phases, deliverables, exit criteria |
| 03 | [implementation](03-implementation.md) | Repo layout, modules, pipeline, conventions |
| 04 | [how it works](04-how-it-works.md) | User-facing walkthrough |
| 05 | [testing](05-testing.md) | Corpus test, matrix, performance budget |
| 06 | [security](06-security.md) | Threat model and guards |
| 07 | [glossary](07-glossary.md) | Every term, in plain English |
| 08 | [design](08-design.md) | The 300 × 210 widget, native menu, phone sheet, and AI defaults |
| 09 | [release](09-release.md) | Build, verify, hashes and owner-gated release steps |
| 10 | [final state](10-final-state.md) | Final v0.1.0 merge, artifact, verification and open-item snapshot |

## Sub-folders

- [`adr/`](adr/) — Architecture Decision Records. One per real decision. Immutable once
  accepted; supersede with a new ADR instead of editing history.
- [`research/`](research/) — Research notes with sources. Dated.
- [`audits/`](audits/) — One senior-engineer review per pass.
- [`code/`](code/) — Long-form, line-by-line explanations of the code.
- [`pr/`](pr/) — One record per pull request, plus the exact squash message.

## Writing rules

- Short sentences. Define jargon on first use, or link the glossary.
- Prefer a table or a diagram over a paragraph.
- Every claim that is not yet tested is marked **unverified**.
- Dates are ISO: `2026-12-10`.
