# `core/src/scan.rs` — find the photos, ignore the rest

## What this file is

Turns "a folder the user dropped" into a sorted list of HEIC files plus two counts: videos
ignored and entries unreadable.

## `ScannedFile`

- **`source: PathBuf`** — where to read.
- **`rel: PathBuf`** — where the file sits relative to the dropped root. This is what
  mirrors `trip/IMG_1.HEIC` into `batch/trip/IMG_1.jpg`.

Both are needed. Using only the absolute path would flatten the structure; using only the
relative path would lose the file.

## `ScanResult`

- **`files`** — HEIC/HEIF files, sorted.
- **`videos`** — `.mov`/`.mp4` count, so the summary can say "ignored 12 clips".
- **`unreadable`** — permission errors, broken links, files that vanished mid-walk.

Counts instead of silent skips: the user should never wonder why 200 photos became 188.

## `scan(inputs, exclude)`

Lines 40–77.

- **`std::fs::metadata(input)`** — follows a symlink the user explicitly passed. That is
  fine: the user chose that path. Symlinks *inside* a walked folder are handled
  differently below.
- **`meta.is_dir()` → `scan_dir`** — recursive.
- **`meta.is_file() && is_heic_path(input)`** — a directly dropped file is accepted only
  with a HEIC/HEIF extension.
- **`rel = input.file_name()`** — a single file has no parent structure to mirror.
- **`sort_by_key(...to_ascii_lowercase())`** — stable, predictable order. The UI list does
  not jump around between runs, and tests can assert the first item.

## `scan_dir(root, exclude, result)`

Lines 80–137.

- **`WalkDir::new(root).follow_links(false)`** — the important security choice. A symlink
  inside a dropped folder could point at `C:\Windows` or a network share; following it
  would turn "convert my photos" into writes in surprising places.
- **`if let Some(excluded) = exclude { if path.starts_with(excluded) { continue; } }`** —
  the output root is skipped, so a run never re-converts its own output. This is a
  best-effort lexical check on paths we generated, not an untrusted-name check.
- **`if file_type.is_symlink() { continue; }`** — even with `follow_links(false)`, skip the
  link entry explicitly. Belt and braces, and it documents the intent.
- **`if !file_type.is_file() { continue; }`** — directories, sockets and devices are not
  photos.
- **extension match** — `heic`/`heif` are collected; `mov`/`mp4` increment `videos`;
  everything else is ignored.
- **`strip_prefix(root)`** — builds `rel`. If that somehow fails, fall back to the file
  name so one odd path does not lose the photo.

## Why not trust the extension?

The extension is only a cheap filter. `decode_heic` sniffs the container bytes before
decoding, so a `.heic` file that is really a ZIP is rejected as `NotHeic`, not parsed as a
photo. The scan is allowed to be optimistic; the decoder is not.

## Tests

- **`finds_heic_and_counts_videos`** — one `.HEIC`, one `.MOV`, one `.txt` → 1 file,
  1 video.
- **`mirrors_subfolders`** — `trip/a.heif` keeps its `trip/` prefix.
- **`skips_the_output_folder`** — a HEIC inside the excluded output folder is not found.

These are the three behaviours that would silently corrupt a batch if they regressed.
