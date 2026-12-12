# `core/src/decode.rs` — hostile bytes to upright pixels

## What this file is

The only place that calls the HEIC decoder. It takes the file's bytes plus the batch limits
and returns either `DecodedImage` or an error that names the file.

## `DecodedImage`

- **`width`, `height`** — after the decoder applied rotation and crop.
- **`rgba: Vec<u8>`** — four bytes per pixel, ready for any encoder.
- **`has_alpha: bool`** — true only when the photo actually uses transparency. iPhone
  photos normally do not; PNG/WebP use this to drop a useless alpha channel.
- **`exif: Option<Vec<u8>>`** — the EXIF block with orientation already rewritten to 1.
- **`icc: Option<Vec<u8>>`** — the embedded colour profile (often Display P3). Losing this
  is what makes converted iPhone photos look washed out.

## `decode_heic(path, bytes, opts)`

Lines 27–78.

### 1. Sniff the container

```rust
match check_file_type(bytes) {
    FileTypeResult::No | FileTypeResult::Unsupported => return Err(NotHeic),
    FileTypeResult::Supported | FileTypeResult::MayBe => {}
}
```

- **`No`** — not HEIF at all.
- **`Unsupported`** — HEIF with a codec `heifer` cannot decode (JPEG-in-HEIF, AV1, …).
  Rejecting early gives a clear message instead of a deep decoder error.
- **`MayBe`** — a generic HEIF brand; let the decoder make the final call. Refusing it
  would reject valid files.

### 2. Read metadata, but never require it

```rust
let metadata = read_metadata(bytes).ok();
```

A broken EXIF block must not lose the pixels. If metadata parsing fails, the photo still
converts; only the date and colour profile are gone. That is a better trade than failing a
good image because of a malformed tag.

- **`meta.exif.as_deref().map(exif_upright)`** — rewrite orientation to 1 *before* it is
  attached to the output.
- **`meta.icc_profile`** — moved out; `metadata` is consumed here on purpose.

### 3. Build decoder limits

```rust
let options = Options::new()
    .with_max_pixels(opts.max_pixels)
    .with_max_memory_bytes(opts.max_memory_bytes)
    .with_max_threads(1);
```

- **`max_pixels`** — a 64 MP cap. A 10-gigapixel "image" is rejected before allocation.
- **`max_memory_bytes`** — a 512 MB per-file ceiling inside the decoder.
- **`max_threads(1)`** — one thread per file. Parallelism is across files in `job.rs`.
  Letting every worker also use every core would oversubscribe the CPU and multiply the
  memory peak.

### 4. Decode

```rust
let image = decode_rgba8(bytes, &options).map_err(...)?;
```

`heifer` applies the HEIF `irot`/`imir` transforms internally, so `image.data` is already
upright. We do **not** rotate again. The EXIF rewrite above exists precisely because the
pixels are upright while the copied EXIF might still claim a rotation.

### 5. Prove the buffer length

```rust
let expected = (width as usize)
    .checked_mul(height as usize)
    .and_then(|pixels| pixels.checked_mul(4));
if expected != Some(image.data.len()) { return Err(...); }
```

Encoders trust `width × height × 4`. A decoder bug or a truncated buffer would otherwise
panic inside the encoder, or worse, read the wrong pixels. This check turns that into a
normal per-file error. `checked_mul` also avoids an overflow on absurd dimensions.

### 6. Return

`DecodedImage` owns the RGBA buffer and the two optional metadata blobs. The compressed
input bytes are not kept; `job.rs` drops them before encoding.

## Why RGBA and not RGB?

The decoder's natural output is RGBA, and JPEG ignores the alpha byte. Converting to RGB
for JPEG would allocate a second full-size buffer for no benefit. For PNG/WebP the encoder
helper drops alpha only when `has_alpha` is false.

## What this module deliberately does not do

- No file writing. Paths belong to `paths.rs`.
- No format decision. That belongs to `options.rs` and `encode.rs`.
- No attempt to repair a corrupt file. A truncated HEIC is a failed row, not a best-effort
  guess that might produce a misleading image.
