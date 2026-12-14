# `core/src/meta.rs` — the two details encoders ignore

## What this file is

- `copy_mtime` — keep the photo's file date.
- `exif_upright` — rewrite the EXIF orientation tag to 1.

Both are small, and both are user-visible if wrong: a batch that all looks "taken today" or
a photo that displays sideways.

## `copy_mtime(source, target)`

Lines 20–25.

- **`std::fs::metadata(source)?.modified()?`** — reads the source's modified time, not its
  creation time. Explorer's "Date" column and most photo sorters use mtime.
- **`FileTimes::new().set_modified(mtime)`** — builds the standard-library timestamp update.
- **`OpenOptions::new().write(true).open(target)?.set_times(times)`** — opens the existing
  output without truncating it, then applies the timestamp. This uses `std::fs` instead of
  the deprecated `filetime` helper.
- The caller treats a failure as a warning, not a failed conversion: the photo is already
  on disk, and some filesystems (FAT, network shares) reject odd timestamps.

## `exif_upright(exif)`

Lines 32–43.

```rust
let mut out = exif.to_vec();
if let Some(position) = orientation_position(exif) {
    let one = if is_little_endian(exif) { [1, 0] } else { [0, 1] };
    out[position..position + 2].copy_from_slice(&one);
}
out
```

- **`to_vec()` first** — never mutate the caller's bytes. The input may be borrowed from a
  larger decoder buffer.
- **`orientation_position`** — returns `None` for a non-TIFF block or a malformed IFD. In
  that case the block is returned unchanged; we do not guess.
- **`[1, 0]` vs `[0, 1]`** — the value is a SHORT stored in the file's byte order. 1 means
  "top-left, no rotation" in both endiannesses; only the byte sequence differs.
- **`copy_from_slice`** — writes exactly two bytes, no length change, so all other offsets
  in the EXIF block remain valid.

## `is_little_endian(data)`

Lines 46–48. `II*\0` is little-endian TIFF; `MM\0*` is big-endian. The check includes the
length so an empty or 3-byte block cannot be sliced out of bounds.

## `orientation_position(data)`

Lines 51–101. This is a small, defensive TIFF parser.

1. **Length and magic checks** — a block shorter than 8 bytes or with the wrong signature
   is not TIFF; return `None`.
2. **`read_u16` / `read_u32` closures** — each uses `data.get(at..at + n)?` so every read is
   bounds-checked. `?` turns an out-of-range offset into `None`, never a panic. This matters
   because EXIF is attacker-controlled on the phone path.
3. **`ifd0 = read_u32(4)?`** — the TIFF header stores the offset of IFD0 at byte 4.
4. **`count = read_u16(ifd0)?`** — IFD0 starts with a 16-bit entry count.
5. **`entries_start = ifd0.checked_add(2)?`** — skip the count.
6. **Loop `index in 0..count`** — each entry is 12 bytes: tag (2), type (2), count (4),
   value/offset (4).
7. **`tag != 0x0112`** — 0x0112 is Orientation. Anything else is skipped.
8. **`field_type != 3 || value_count != 1`** — Orientation must be a single SHORT. A
   different type or count is malformed; return `None` rather than writing two bytes into
   the middle of a different structure.
9. **`Some(entry + 8)`** — the value field starts 8 bytes into the entry. Because the value
   fits in 4 bytes (one SHORT), it is stored inline, not at an offset.

Every arithmetic step that could overflow uses `checked_add` / `checked_mul`. On a hostile
file, `count` can be 65,535 and `ifd0` can point near the end of the buffer; without checked
math, `entry + 8` could wrap.

## Tests

- **`rewrites_orientation_to_one`** — a synthetic little-endian TIFF with orientation 6
  becomes 1.
- **`leaves_missing_or_broken_data_alone`** — non-EXIF bytes, empty input, and a buffer
  truncated before the value all come back unchanged, with no panic.
- **`big_endian_works`** — the same rewrite in `MM` byte order.

The truncation test is the important one: it proves the parser returns `None` instead of
reading past the end.

## Why rewrite instead of removing the tag?

Removing the orientation entry would shift every later IFD entry and require rebuilding the
block. Writing `1` in place is two bytes, cannot break offsets, and every viewer understands
it. `heifer` already made the pixels upright, so 1 is the truth.
