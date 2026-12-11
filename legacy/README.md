# legacy/ — the original Python converter

Kept for reference and as a fallback. **Not used by the app.** Do not delete without the
owner's say-so.

## What it is

- `heic_to_jpg.py` — batch HEIC → JPG/PNG using Pillow + `pillow-heif`.
- `Convert HEIC.bat` — Windows drag-and-drop wrapper that installs the Python packages
  on first run.
- `README-python.md` — the original usage notes.

## Why it is kept

Several of its decisions are correct and were carried into the native design:

- JPEG q95 with **4:4:4** (no chroma blur).
- Keep **EXIF** and the **ICC** profile (Display P3).
- Normalise rotation and reset the orientation tag.
- Copy the source file's **mtime** so Explorer sorts correctly.
- **Atomic** `.part` writes, skip existing files, keep going on a corrupt file.
- Mirror subfolders, ignore Live Photo `.MOV` files.

The native app must match or beat these behaviours before it replaces this script.

## Running it (unchanged)

```sh
py heic_to_jpg.py "C:\path\to\photos" --format jpg
```

```bat
Convert HEIC.bat "C:\path\to\photos"
```
