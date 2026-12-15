//! Turn HEIC bytes into upright RGBA pixels plus the metadata we want to keep.
//!
//! Everything here treats the input as hostile. The decoder gets hard limits on
//! pixels and memory, and the file size is checked before we even call it. That
//! matters most on the phone path, where a stranger on the Wi-Fi can send the
//! bytes.

use crate::meta::exif_upright;
use crate::options::ConvertOptions;
use crate::{CoreError, Result};
use heifer::{check_file_type, decode_rgba8, read_metadata, FileTypeResult, Options};
use std::path::Path;

/// A decoded photo, ready to encode.
#[derive(Debug, Clone)]
pub struct DecodedImage {
    /// Width after rotation and crop.
    pub width: u32,
    /// Height after rotation and crop.
    pub height: u32,
    /// Interleaved RGBA, 4 bytes per pixel.
    pub rgba: Vec<u8>,
    /// True when the alpha channel carries real transparency.
    pub has_alpha: bool,
    /// EXIF block with orientation reset to 1, when the file had one.
    pub exif: Option<Vec<u8>>,
    /// Embedded ICC colour profile, when the file had one.
    pub icc: Option<Vec<u8>>,
}

/// Decode `bytes`, which must be the contents of `path`.
///
/// `heifer` applies the HEIF `irot`/`imir` transforms for us, so the pixels are
/// already upright. We still rewrite the EXIF orientation to 1 before it is
/// copied to the output; otherwise a viewer would rotate the photo twice.
pub fn decode_heic(path: &Path, bytes: &[u8], opts: &ConvertOptions) -> Result<DecodedImage> {
    match check_file_type(bytes) {
        FileTypeResult::No | FileTypeResult::Unsupported => {
            return Err(CoreError::NotHeic(path.to_path_buf()));
        }
        // MayBe is a generic HEIF brand. Let the decoder make the final call.
        FileTypeResult::Supported | FileTypeResult::MayBe => {}
    }

    // Metadata is optional: a photo with a broken EXIF block still has good
    // pixels, and losing the date is better than losing the photo.
    let metadata = read_metadata(bytes).ok();
    let exif = metadata
        .as_ref()
        .and_then(|meta| meta.exif.as_deref())
        .map(exif_upright);
    let icc = metadata.and_then(|meta| meta.icc_profile);

    // One thread per file. Parallelism happens one level up, across files, so
    // four workers do not each try to use all cores and fight over memory.
    let options = Options::new()
        .with_max_pixels(opts.max_pixels)
        .with_max_memory_bytes(opts.max_memory_bytes)
        .with_max_threads(1);

    let image = decode_rgba8(bytes, &options).map_err(|error| CoreError::Decode {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;

    // The encoder trusts its buffer length. Prove it here, once, instead of
    // letting a mismatch panic inside the encoder.
    let expected = (image.width as usize)
        .checked_mul(image.height as usize)
        .and_then(|pixels| pixels.checked_mul(4));
    if expected != Some(image.data.len()) {
        return Err(CoreError::Decode {
            path: path.to_path_buf(),
            message: "decoder returned a buffer of the wrong size".to_string(),
        });
    }

    Ok(DecodedImage {
        width: image.width,
        height: image.height,
        rgba: image.data,
        has_alpha: image.has_alpha,
        exif,
        icc,
    })
}
