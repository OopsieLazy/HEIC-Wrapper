# `core/src/encode.rs` — pixels plus metadata into a real file

## What this file is

Two steps, always in this order:

1. Encode pixels with the right encoder.
2. Re-open the encoded bytes with `img-parts` and insert EXIF and ICC.

The encoders in `image` and `jpeg-encoder` know nothing about EXIF or colour profiles.
`img-parts` knows the container chunks. Splitting the job keeps each dependency doing what
it is good at.

## `encode_image(path, image, format, quality)`

Lines 23–36.

- **`match format`** — one branch per format. No dynamic dispatch, no "guess from the
  extension". The caller already chose.
- **`quality.clamp(1, 100)`** — only JPEG uses it. Clamping here means a bad caller cannot
  make `jpeg-encoder` panic.
- **`attach_metadata(...)`** — every format goes through the same patch step.

## `encode_jpeg(path, image, quality)`

Lines 43–64.

- **`Encoder::new(&mut out, quality)`** — writes into a `Vec<u8>`, so the file is not
  touched until the whole image is ready.
- **`set_sampling_factor(R_4_4_4)`** — full chroma resolution. The alternative (4:2:0)
  averages colour every other pixel and softens edges. At q95, 4:4:4 is the "looks like the
  original" choice; files are larger, which is why the format guide says so.
- **`u16::try_from(width/height)`** — JPEG's header stores dimensions as 16-bit. A
  70,000-pixel-wide image is impossible to represent. Returning a named error beats a
  silent truncation.
- **`ColorType::Rgba`** — `jpeg-encoder` ignores the alpha byte. Passing RGBA avoids
  building a second RGB buffer.

## `encode_webp(path, image)`

Lines 67–75.

- **`let mut rgb = Vec::new()`** — scratch storage owned by this function, so a slice into
  it stays valid for the encoder call.
- **`lossless_pixels(image, &mut rgb)`** — returns either the original RGBA slice or a newly
  built RGB slice, plus the matching `ExtendedColorType`.
- **`WebPEncoder::new_lossless`** — lossless only, by decision (ADR-0008). No quality
  parameter exists, which is why the CLI says `--quality` is ignored.

## `encode_png(path, image)`

Lines 78–86. Same shape as WebP. `PngEncoder::new` uses the crate's default compression;
Phase 1 did not tune it because decode speed and file size were both acceptable.

## `lossless_pixels(image, rgb_scratch)`

Lines 93–103.

- **`if image.has_alpha`** — keep RGBA when transparency is real.
- **`else *rgb_scratch = to_rgb(&image.rgba)`** — drop the unused alpha channel.
- **`(&image.rgba, Rgba8)` / `(rgb_scratch, Rgb8)`** — the colour type must match the buffer
  length exactly; `image` validates this and returns an error otherwise.

Measured effect: a 24 MP PNG fell from 32.9 MB to 28.5 MB with no visual change. WebP also
shrank. This was Phase 1 finding B4.

## `to_rgb(rgba)`

Lines 106–112.

- **`Vec::with_capacity(rgba.len() / 4 * 3)`** — exact output size, no reallocation.
- **`rgba.as_chunks::<4>()`** — split the flat RGBA bytes into `[u8; 4]` pixels, then check
  that the remainder is empty. The decoder's length check guarantees every pixel has four
  channels; the array type makes that shape explicit to Rust and satisfies current Clippy.
- **`extend_from_slice(&pixel[..3])`** — copy R, G, B; skip A.

## `attach_metadata(path, pixels, image, format)`

Lines 119–167.

For each format:

1. **`Jpeg::from_bytes` / `WebP::from_bytes` / `Png::from_bytes`** — parse the just-encoded
   bytes. Parsing our own output is cheap and proves the container is well-formed before we
   patch it.
2. **`set_exif(image.exif.clone().map(Bytes::from))`** — `None` removes/leaves no EXIF. The
   clone is needed because `img-parts` takes owned bytes.
3. **`set_icc_profile(...)`** — same for the colour profile.
4. **`.encoder().write_to(&mut out)`** — rewrite the container with the new chunks.

**`Vec::with_capacity(pixels.len() + 64 * 1024)`** — metadata is usually a few KB; the extra
capacity avoids a reallocation without over-allocating.

### The silent limit

`img-parts` will not write a JPEG APP2 segment larger than the format allows. An ICC
profile over roughly 16.7 MB (or EXIF over roughly 65 KB) is dropped rather than producing
an invalid JPEG. Real phone photos are far below both. The pixels still convert; the
metadata is simply absent. This is documented in `03-implementation.md` and the audit, not
hidden.

## `encode_error(path, message)`

Lines 170–175. Builds `CoreError::Encode` with the source path, so a failed row in the UI
can say which file failed. An earlier version used an empty path and lost that context
(finding B5).

## What this module deliberately does not do

- No filename decision; `job.rs` plans targets.
- No file write; `paths::write_atomic` owns that.
- No orientation math; the pixels arrive upright and EXIF was fixed in `decode.rs`/`meta.rs`.
