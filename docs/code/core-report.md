# `core/src/report.rs` — the shape the UI draws

## What this file is

Plain data. No file I/O, no threads, no decisions. A `BatchReport` is what `convert_batch`
returns; a `Progress` is what the callback receives once per file.

Keeping this separate means the UI can be written against a stable struct without importing
the conversion machinery.

## `Status`

`Ok | Skipped | Error`.

- **`Ok`** — converted and written.
- **`Skipped`** — the target already existed and `overwrite` was off.
- **`Error`** — something failed; `FileOutcome.message` says what.

**`as_str()`** returns `"converted"`, `"skipped"`, `"failed"` for the CLI and logs. A
`Display` impl would work too, but a short method makes the intent explicit and avoids
allocating.

## `FileOutcome`

| Field | Meaning |
| --- | --- |
| `source` | input path |
| `target` | output path, when one was written |
| `status` | Ok / Skipped / Error |
| `message` | error detail or non-fatal warning |
| `bytes_in` | source size |
| `bytes_out` | output size |
| `elapsed` | time spent on this file |

Constructors:

- **`ok(...)`** — status `Ok`, target present, no message.
- **`skipped(...)`** — status `Skipped`, target present, message `"already exists"`,
  `bytes_out` 0. The UI can still reveal where the existing file is.
- **`error(source, message)`** — status `Error`, no target, zero sizes. Bytes are zero
  because we may not have read the file at all (size cap, permissions).
- **`with_note(note)`** — attaches a warning **without changing the status**. Used when the
  photo converted but the timestamp copy failed. A warning must not turn a good conversion
  into a failure.

## `BatchReport`

- **`batch_dir`** — the timestamped folder, or `out_root` when nothing was found.
- **`files`** — one outcome per scanned file, in **scan order**, not completion order.
- **`elapsed`** — wall clock for the whole run.
- **`videos` / `unreadable`** — counts from the scan.

Summary methods (`converted`, `skipped`, `failed`, `bytes_out`) are simple filters/sums. They
exist so the CLI and UI do not each reimplement the counting and disagree.

## `Progress`

- **`done`** — files finished so far, including this one.
- **`total`** — files in the batch.
- **`source`** — the file that just finished.
- **`status`** — what happened.

The callback is called from one thread at a time (the collection loop in `job.rs`), so a UI
callback can touch widgets without its own mutex. That is a deliberate part of the contract,
documented on `convert_batch`.

## Why `Option<PathBuf>` for target?

A failed file has no output. An empty `PathBuf` would be a lie that every consumer has to
remember to check. `Option` makes the absence explicit and forces the UI to handle it.

## Why `Duration` and not milliseconds?

`Duration` is the standard type and formats cleanly. The CLI converts to seconds for
display; the UI can choose its own unit. Storing a `u64` would bake in a choice.
