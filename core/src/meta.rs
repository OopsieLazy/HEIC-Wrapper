//! Metadata details that no encoder handles for us.
//!
//! Two jobs live here:
//!
//! 1. **Keep photos upright.** `heifer` applies the HEIF `irot`/`imir`
//!    transforms, so the pixels we get are already the right way up. But the
//!    EXIF block we copy may still say "rotate 90°". A viewer would then rotate
//!    an already-upright photo. We rewrite that one tag to 1.
//! 2. **Keep the file date.** Explorer sorts photos by modified time, so the
//!    output copies the source's mtime. Without this, a whole batch looks like
//!    it was taken today.

use std::{
    fs::{FileTimes, OpenOptions},
    path::Path,
};

/// Copy the modified time from `source` to `target`.
///
/// Best effort: a filesystem that refuses the call (FAT with odd timestamps,
/// for example) must not fail an otherwise good conversion. The caller decides
/// whether to surface the failure.
pub fn copy_mtime(source: &Path, target: &Path) -> std::io::Result<()> {
    let mtime = std::fs::metadata(source)?.modified()?;
    let times = FileTimes::new().set_modified(mtime);
    OpenOptions::new()
        .write(true)
        .open(target)?
        .set_times(times)
}

/// Return a copy of `exif` whose orientation tag says 1 (upright).
///
/// If the block is not TIFF-shaped, or has no orientation tag, it comes back
/// unchanged. We never trust offsets without checking them against the buffer
/// length: EXIF is attacker-controlled input on the phone path.
pub fn exif_upright(exif: &[u8]) -> Vec<u8> {
    let mut out = exif.to_vec();
    if let Some(position) = orientation_position(exif) {
        // The value is a SHORT stored in the file's byte order. 1 means
        // "top-left, no rotation" in both endiannesses.
        let one: [u8; 2] = if is_little_endian(exif) {
            [1, 0]
        } else {
            [0, 1]
        };
        out[position..position + 2].copy_from_slice(&one);
    }
    out
}

/// True for `II*\0`; false for `MM\0*` or anything else.
fn is_little_endian(data: &[u8]) -> bool {
    data.len() >= 4 && &data[0..4] == b"II*\0"
}

/// Byte offset of the orientation value, if it is a single SHORT in IFD0.
fn orientation_position(data: &[u8]) -> Option<usize> {
    if data.len() < 8 {
        return None;
    }
    let little = is_little_endian(data);
    if !little && &data[0..4] != b"MM\0*" {
        return None;
    }

    let read_u16 = |at: usize| -> Option<u16> {
        let bytes: [u8; 2] = data.get(at..at + 2)?.try_into().ok()?;
        Some(if little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        })
    };
    let read_u32 = |at: usize| -> Option<u32> {
        let bytes: [u8; 4] = data.get(at..at + 4)?.try_into().ok()?;
        Some(if little {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        })
    };

    // IFD0 starts at the offset stored in the TIFF header.
    let ifd0 = read_u32(4)? as usize;
    let count = read_u16(ifd0)? as usize;
    let entries_start = ifd0.checked_add(2)?;

    for index in 0..count {
        let entry = entries_start.checked_add(index.checked_mul(12)?)?;
        // Each entry is 12 bytes: tag(2) type(2) count(4) value(4).
        let tag = read_u16(entry)?;
        if tag != 0x0112 {
            continue;
        }
        let field_type = read_u16(entry + 2)?;
        let value_count = read_u32(entry + 4)?;
        // Type 3 is SHORT. A count other than 1 is not a normal orientation.
        if field_type != 3 || value_count != 1 {
            return None;
        }
        return Some(entry + 8);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Little-endian TIFF with one orientation entry set to 6.
    fn sample_le(orientation: u16) -> Vec<u8> {
        let mut data = b"II*\0".to_vec();
        data.extend_from_slice(&8u32.to_le_bytes()); // IFD0 offset
        data.extend_from_slice(&1u16.to_le_bytes()); // one entry
        data.extend_from_slice(&0x0112u16.to_le_bytes()); // orientation
        data.extend_from_slice(&3u16.to_le_bytes()); // SHORT
        data.extend_from_slice(&1u32.to_le_bytes()); // count
        data.extend_from_slice(&orientation.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes()); // next IFD
        data
    }

    #[test]
    fn copies_modified_time_with_standard_library() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.jpg");
        let target = dir.path().join("target.jpg");
        std::fs::write(&source, b"source").unwrap();
        std::fs::write(&target, b"target").unwrap();

        let expected =
            std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        OpenOptions::new()
            .write(true)
            .open(&source)
            .unwrap()
            .set_times(FileTimes::new().set_modified(expected))
            .unwrap();

        copy_mtime(&source, &target).unwrap();

        assert_eq!(
            std::fs::metadata(&source).unwrap().modified().unwrap(),
            std::fs::metadata(&target).unwrap().modified().unwrap()
        );
    }

    #[test]
    fn rewrites_orientation_to_one() {
        let exif = sample_le(6);
        let fixed = exif_upright(&exif);
        assert_eq!(&fixed[18..20], &1u16.to_le_bytes());
    }

    #[test]
    fn leaves_missing_or_broken_data_alone() {
        assert_eq!(exif_upright(b"not exif"), b"not exif");
        assert_eq!(exif_upright(&[]), Vec::<u8>::new());

        // Truncated after the tag but before its value: nothing to rewrite,
        // and importantly no panic.
        let short = sample_le(6)[..17].to_vec();
        assert_eq!(exif_upright(&short), short);
    }

    #[test]
    fn big_endian_works() {
        let mut data = b"MM\0*".to_vec();
        data.extend_from_slice(&8u32.to_be_bytes());
        data.extend_from_slice(&1u16.to_be_bytes());
        data.extend_from_slice(&0x0112u16.to_be_bytes());
        data.extend_from_slice(&3u16.to_be_bytes());
        data.extend_from_slice(&1u32.to_be_bytes());
        data.extend_from_slice(&6u16.to_be_bytes());
        data.extend_from_slice(&0u32.to_be_bytes());

        let fixed = exif_upright(&data);
        assert_eq!(&fixed[18..20], &1u16.to_be_bytes());
    }
}
