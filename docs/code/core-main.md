# `core/src/main.rs` — the `heic-drop` CLI

## What this file is

A thin front end over the library. It exists so the engine can be tested on 316 real photos
before a window exists. The desktop app will call the same functions; nothing here is a
second implementation.

## `Cli`

`clap` derive turns this struct into argument parsing and `--help`.

| Field | Flag | Default | Why |
| --- | --- | --- | --- |
| `inputs` | positional, required | — | files or folders |
| `out` | `-o, --out` | Desktop root | manual override for testing |
| `format` | `-f, --format` | JPEG | per-batch choice |
| `quality` | `-q, --quality` | 95, 1–100 | JPEG only |
| `overwrite` | `--overwrite` | false | replace existing outputs |
| `workers` | `-w, --workers` | automatic | manual tuning/debugging |

**`value_parser!(u8).range(1..=100)`** — clap rejects 0 or 200 before `main` runs, so the
error message is about the flag, not a panic deep in the encoder.

## `FormatArg`

A CLI-only enum so `clap` can generate `--format jpeg|webp|png` and an alias `jpg`. The
`From` impl maps it to the library's `OutputFormat`. Keeping the two types separate means
the library does not depend on `clap`.

## `main()`

Lines 76–81.

```rust
if let Err(error) = run() {
    eprintln!("heic-drop: {error}");
    std::process::exit(1);
}
```

A batch-level error (no Desktop, cannot create folder) prints one line and exits non-zero.
Per-file errors are handled inside `run` and also produce exit code 1 at the end.

## `run()`

Lines 84–166.

1. **Parse** — `Cli::parse()`.
2. **Resolve output root** — `--out`, else `paths::output_root()?`.
3. **Build options** — format, quality, overwrite, optional workers (`.max(1)`).
4. **WebP note** — prints that `--quality` is ignored. Honest UI beats a silent no-op.
5. **Header line** — format, quality or "lossless", worker count.
6. **`convert_batch(..., print_progress)?`** — the engine does the work.
7. **Empty batch** — prints "No HEIC photos found", plus the video count if any.
8. **Summary** — elapsed, batch folder, converted/skipped/failed, ignored videos, unreadable
   entries.
9. **Failure list** — each failed file with its message, on stderr.
10. **Exit code** — `1` if any file failed, so scripts can notice a partly failed batch.

## `print_progress(progress)`

Lines 169–192.

- **`width = 24`** — a bar that fits an 80-column terminal alongside the counters and name.
- **`saturating_mul` + `checked_div`** — `done * width / total`, with no divide-by-zero if
  `total` is 0 and no overflow on a huge batch. An earlier version used plain `*` and `/`
  (finding B6).
- **`"#".repeat(filled)` / `"-".repeat(width - filled)`** — no dependency for a progress bar.
- **`\r` and `flush`** — overwrite the same line instead of scrolling.
- **`truncate(&name, 36)`** — long filenames would wrap and break the one-line bar.
- The callback is called one file at a time by `convert_batch`, so no locking is needed.

## `truncate(text, max)`

Lines 195–201. Counts **characters**, not bytes, so an emoji filename is cut cleanly and an
ellipsis is added. A byte slice could panic on a multi-byte boundary.

## Why a CLI at all?

The owner's requirement was a native app, not a terminal tool. The CLI is scaffolding with a
long life: it is how the engine is measured, how a regression is bisected, and how the phone
server's per-file path can be exercised without a phone. It is small enough that maintaining
it costs almost nothing.
