# `core/src/job.rs` — one file, then the whole batch

This is the module with the failure policy. Read it as: "what happens when file 187 is
corrupt?" The answer must be "file 187 fails, files 188–316 still convert".

## `Job`

A private struct: `source` and `target`. Planning produces a `Vec<Job>`; workers only need
these two paths.

## `convert_batch(inputs, out_root, opts, progress)`

Lines 35–120.

### 1. Scan first

```rust
let scanned = scan::scan(inputs, Some(out_root));
```

The output root is excluded so a run cannot re-convert its own output.

### 2. Empty is not an error

If `scanned.files.is_empty()`, return a report with no files and `batch_dir = out_root`.
No folder is created. The CLI prints "No HEIC photos found"; the UI shows an empty state.
Creating an empty timestamped folder for a wrong drop would be clutter.

### 3. Create one batch folder

`paths::create_batch_dir(out_root)?` — the only `?` that can fail the whole batch. If we
cannot create the destination, there is nothing sensible to do per file.

### 4. Plan every target before converting

`plan_jobs(...)` builds all target paths up front. Why?

- Collisions can be resolved deterministically, without depending on which worker finishes
  first.
- A bad path is caught before any bytes are written.
- The `used` set is shared across the whole batch, so `IMG_1` and `img_1` cannot both slip
  through.

### 5. Bound the worker count

```rust
let threads = opts.workers.max(1).min(total);
```

- `max(1)` — a caller passing 0 still gets one worker instead of a hang.
- `min(total)` — no point spawning 4 workers for 2 files.

### 6. Scoped threads and a shared index

```rust
let next = AtomicUsize::new(0);
std::thread::scope(|scope| { ... });
```

Each worker does `next.fetch_add(1, Relaxed)` to claim the next job index. Relaxed ordering
is enough: the counter only hands out unique indices; it does not publish data. Job data is
read-only and borrowed by the scope, so no `Arc` is needed.

`std::thread::scope` means the threads are guaranteed to finish before the function returns.
No detached worker can outlive the borrowed `jobs` slice.

### 7. Panic isolation

```rust
let outcome = catch_unwind(AssertUnwindSafe(|| convert_one(...)))
    .unwrap_or_else(|_| FileOutcome::error(source, "the decoder panicked..."));
```

- A panic in the decoder becomes **one Error row**.
- `AssertUnwindSafe` is justified because `convert_one` owns its data and shares no mutable
  state. The only cross-thread state is the atomic index and the mpsc sender, both safe.
- This is a backstop. It does not make a panic acceptable; it makes a hostile file cost one
  row instead of the process.

### 8. Progress while work happens

The main scope thread drains the mpsc receiver in a `for` loop. Each result triggers the
`progress` callback immediately, so the bar moves during the run, not in a burst at the end.

`done = collected.len() + 1` — the result being handled is the next completed file.

### 9. Restore scan order

Workers finish out of order. `collected` stores `(index, outcome)`, then sorts by index.
The UI list therefore matches the scan order and does not jump between runs.

## `plan_jobs(files, batch_dir, opts)`

Lines 123–155.

For each scanned file:

1. **Start at `batch_dir`** — never at the source folder.
2. **Mirror the relative parent** — each `Component::Normal` is sanitised and pushed. A
   `ParentDir` is ignored, not followed; a phone-supplied `../` cannot climb out.
3. **Sanitise the stem** — same rules as the folder components.
4. **`unique_target`** — resolves collisions case-insensitively.
5. **`ensure_within(batch_dir, &target)?`** — the final proof. Even if a sanitising bug let
   something odd through, this rejects the target and fails the batch before writing.
6. **Push a `Job`**.

## `convert_one(source, target, opts)`

Lines 162–233. The order is the security design:

1. **`metadata`** — get the size without reading contents.
2. **size cap** — reject over `max_file_bytes` **before** `fs::read`. A 70 MB file is tested:
   rejected in ~0.0 s, no large allocation.
3. **exists + `!overwrite`** — return `Skipped` before spending CPU.
4. **`fs::read`** — now it is safe to allocate: the file is known to be under the cap.
5. **`decode_heic`** — container sniff, metadata, limited decode, buffer check.
6. **`drop(bytes)`** — free the compressed input before encoding. At 48 MP the RGBA frame is
   already large; holding both doubles the peak.
7. **`encode_image`** — pixels plus EXIF/ICC.
8. **`write_atomic`** — `.part`, flush, rename.
9. **`FileOutcome::ok`** — record sizes and time.
10. **`copy_mtime`** — a failure becomes `with_note`, **not** an error. The photo is already
    safely on disk.

## Why one file's failure cannot stop the batch

Two independent mechanisms:

- Normal errors are returned as `FileOutcome`, not propagated with `?`.
- Panics are caught at the worker boundary.

The only batch-level `?` is batch-folder creation and job planning. Those are all-or-nothing
by nature: if the destination is unwritable, every file would fail anyway.

## What is not here

No UI, no server, no retry logic, no partial-file cleanup beyond `.part`. Retrying a
transient OS error automatically could turn one bad file into a loop; the user can re-run
with `--overwrite` if needed.
