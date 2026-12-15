//! Encode RGBA pixels to JPEG, WebP or PNG, then put EXIF and the ICC profile
//! back into the file.
//!
//! The encoders in `image` write pixels only. They have no idea about EXIF or
//! colour profiles, and losing the ICC profile is what makes iPhone photos look
//! washed out. `img-parts` knows how to insert those container chunks, so we
//! encode first and patch the container second.

use crate::decode::DecodedImage;
use crate::options::OutputFormat;
use crate::{CoreError, Result};
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::{ExtendedColorType, ImageEncoder};
use img_parts::{jpeg::Jpeg, png::Png, webp::WebP, Bytes, ImageEXIF, ImageICC};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use std::path::Path;

/// Encode one decoded photo and attach its metadata.
///
/// `quality` is used by JPEG only. WebP is lossless in this build, and PNG is
/// always lossless, so the number is ignored for those two formats.
pub fn encode_image(
    path: &Path,
    image: &DecodedImage,
    format: OutputFormat,
    quality: u8,
) -> Result<Vec<u8>> {
    let pixels = match format {
        OutputFormat::Jpeg => encode_jpeg(path, image, quality.clamp(1, 100))?,
        OutputFormat::Webp => encode_webp(path, image)?,
        OutputFormat::Png => encode_png(path, image)?,
    };

    attach_metadata(path, pixels, image, format)
}

/// JPEG with 4:4:4 sampling.
///
/// 4:4:4 keeps full colour resolution instead of averaging neighbouring chroma
/// values. Files are slightly bigger, edges stay sharp, and at quality 95 the
/// difference from the original is hard to see.
fn encode_jpeg(path: &Path, image: &DecodedImage, quality: u8) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, quality);
    encoder.set_sampling_factor(SamplingFactor::R_4_4_4);

    // JPEG stores dimensions as `u16`, so 65,535 is the hard ceiling.
    let width = u16::try_from(image.width).map_err(|_| CoreError::Encode {
        path: path.to_path_buf(),
        message: format!("width {} is too large for JPEG", image.width),
    })?;
    let height = u16::try_from(image.height).map_err(|_| CoreError::Encode {
        path: path.to_path_buf(),
        message: format!("height {} is too large for JPEG", image.height),
    })?;

    // `jpeg-encoder` ignores the alpha byte in RGBA, which is exactly what we
    // want: JPEG has no alpha, and this avoids building a second RGB buffer.
    encoder
        .encode(&image.rgba, width, height, ColorType::Rgba)
        .map_err(|error| encode_error(path, error.to_string()))?;
    Ok(out)
}

/// Lossless WebP.
fn encode_webp(path: &Path, image: &DecodedImage) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut rgb = Vec::new();
    let (pixels, color) = lossless_pixels(image, &mut rgb);
    WebPEncoder::new_lossless(&mut out)
        .encode(pixels, image.width, image.height, color)
        .map_err(|error| encode_error(path, error.to_string()))?;
    Ok(out)
}

/// Lossless PNG with default compression.
fn encode_png(path: &Path, image: &DecodedImage) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut rgb = Vec::new();
    let (pixels, color) = lossless_pixels(image, &mut rgb);
    PngEncoder::new(&mut out)
        .write_image(pixels, image.width, image.height, color)
        .map_err(|error| encode_error(path, error.to_string()))?;
    Ok(out)
}

/// Choose RGB or RGBA for the lossless formats and pick the matching colour type.
///
/// iPhone photos are almost always opaque. Dropping an unused alpha channel
/// makes PNG and WebP roughly a quarter smaller with no visible change. The
/// caller owns the temporary RGB buffer so the returned slice stays valid.
fn lossless_pixels<'a>(
    image: &'a DecodedImage,
    rgb_scratch: &'a mut Vec<u8>,
) -> (&'a [u8], ExtendedColorType) {
    if image.has_alpha {
        (&image.rgba, ExtendedColorType::Rgba8)
    } else {
        *rgb_scratch = to_rgb(&image.rgba);
        (rgb_scratch, ExtendedColorType::Rgb8)
    }
}

/// Drop every fourth byte (alpha) from an RGBA buffer.
fn to_rgb(rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len() / 4 * 3);
    let (pixels, remainder) = rgba.as_chunks::<4>();
    debug_assert!(remainder.is_empty());
    for pixel in pixels {
        out.extend_from_slice(&pixel[..3]);
    }
    out
}

/// Insert EXIF/ICC into the container produced above.
///
/// The block is parsed and rewritten with `img-parts`. If a profile is larger
/// than a JPEG segment allows, `img-parts` drops it rather than producing an
/// invalid file; the pixels still convert.
fn attach_metadata(
    path: &Path,
    pixels: Vec<u8>,
    image: &DecodedImage,
    format: OutputFormat,
) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(pixels.len() + 64 * 1024);

    match format {
        OutputFormat::Jpeg => {
            let mut jpeg =
                Jpeg::from_bytes(Bytes::from(pixels)).map_err(|error| CoreError::Encode {
                    path: path.to_path_buf(),
                    message: format!("could not re-read JPEG to add metadata: {error}"),
                })?;
            jpeg.set_exif(image.exif.clone().map(Bytes::from));
            jpeg.set_icc_profile(image.icc.clone().map(Bytes::from));
            jpeg.encoder()
                .write_to(&mut out)
                .map_err(|error| encode_error(path, error.to_string()))?;
        }
        OutputFormat::Webp => {
            let mut webp =
                WebP::from_bytes(Bytes::from(pixels)).map_err(|error| CoreError::Encode {
                    path: path.to_path_buf(),
                    message: format!("could not re-read WebP to add metadata: {error}"),
                })?;
            webp.set_exif(image.exif.clone().map(Bytes::from));
            webp.set_icc_profile(image.icc.clone().map(Bytes::from));
            webp.encoder()
                .write_to(&mut out)
                .map_err(|error| encode_error(path, error.to_string()))?;
        }
        OutputFormat::Png => {
            let mut png =
                Png::from_bytes(Bytes::from(pixels)).map_err(|error| CoreError::Encode {
                    path: path.to_path_buf(),
                    message: format!("could not re-read PNG to add metadata: {error}"),
                })?;
            png.set_exif(image.exif.clone().map(Bytes::from));
            png.set_icc_profile(image.icc.clone().map(Bytes::from));
            png.encoder()
                .write_to(&mut out)
                .map_err(|error| encode_error(path, error.to_string()))?;
        }
    }

    Ok(out)
}

/// Build an encode error that names the file the UI is showing.
fn encode_error(path: &Path, message: String) -> CoreError {
    CoreError::Encode {
        path: path.to_path_buf(),
        message,
    }
}
