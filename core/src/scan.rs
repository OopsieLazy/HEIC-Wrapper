//! Find the HEIC/HEIF files in whatever the user dropped, and ignore the rest.
//!
//! iPhone Live Photos are a HEIC still plus a `.MOV` clip with the same name.
//! We convert the still and count the clip, so the summary can say
//! "ignoring 12 video clips" instead of silently confusing the user.
//!
//! Symlinks inside a dropped folder are skipped. A link could point at a
//! network share or at a system folder, and following it would turn a simple
//! "convert this folder" into writes in surprising places.

use crate::options::is_heic_path;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// One file found by [`scan`], with its path relative to the input folder.
///
/// The relative path is what mirrors subfolders inside the batch folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedFile {
    /// Absolute or caller-supplied path to the HEIC file.
    pub source: PathBuf,
    /// Path relative to the scanned root, used to mirror folders.
    pub rel: PathBuf,
}

/// Everything a scan found.
#[derive(Debug, Default, Clone)]
pub struct ScanResult {
    /// HEIC/HEIF files, sorted by relative path.
    pub files: Vec<ScannedFile>,
    /// Number of `.mov`/`.mp4` files seen and skipped.
    pub videos: usize,
    /// Entries we could not read (permissions, broken links, vanished files).
    pub unreadable: usize,
}

/// Scan a list of files and folders.
///
/// - A folder is walked recursively, without following symlinks.
/// - A file is accepted only if it has a HEIC/HEIF extension.
/// - `exclude` is skipped entirely; pass the output root so a run never
///   re-converts its own output.
pub fn scan(inputs: &[PathBuf], exclude: Option<&Path>) -> ScanResult {
    let mut result = ScanResult::default();

    for input in inputs {
        let meta = match std::fs::metadata(input) {
            Ok(meta) => meta,
            Err(_) => {
                result.unreadable += 1;
                continue;
            }
        };

        if meta.is_dir() {
            scan_dir(input, exclude, &mut result);
        } else if meta.is_file() && is_heic_path(input) {
            let rel = input
                .file_name()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("image.heic"));
            result.files.push(ScannedFile {
                source: input.clone(),
                rel,
            });
        }
    }

    result
        .files
        .sort_by_key(|file| file.rel.to_string_lossy().to_ascii_lowercase());
    result
}

/// Walk one folder and append what we find.
fn scan_dir(root: &Path, exclude: Option<&Path>, result: &mut ScanResult) {
    for entry in WalkDir::new(root).follow_links(false).into_iter() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                result.unreadable += 1;
                continue;
            }
        };

        let path = entry.path();
        if let Some(excluded) = exclude {
            if path.starts_with(excluded) {
                continue;
            }
        }

        let file_type = entry.file_type();
        if file_type.is_symlink() {
            // Skipped on purpose: see the module comment.
            continue;
        }
        if !file_type.is_file() {
            continue;
        }

        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase());

        match extension.as_deref() {
            Some("heic") | Some("heif") => {
                let rel = path
                    .strip_prefix(root)
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|_| {
                        path.file_name()
                            .map(PathBuf::from)
                            .unwrap_or_else(|| PathBuf::from("image.heic"))
                    });
                result.files.push(ScannedFile {
                    source: path.to_path_buf(),
                    rel,
                });
            }
            Some("mov") | Some("mp4") => result.videos += 1,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_heic_and_counts_videos() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::write(dir.path().join("IMG_1.HEIC"), b"x").expect("write");
        std::fs::write(dir.path().join("IMG_1.MOV"), b"x").expect("write");
        std::fs::write(dir.path().join("notes.txt"), b"x").expect("write");

        let found = scan(&[dir.path().to_path_buf()], None);
        assert_eq!(found.files.len(), 1);
        assert_eq!(found.files[0].rel, PathBuf::from("IMG_1.HEIC"));
        assert_eq!(found.videos, 1);
    }

    #[test]
    fn mirrors_subfolders() {
        let dir = tempfile::tempdir().expect("temp dir");
        let sub = dir.path().join("trip");
        std::fs::create_dir(&sub).expect("mkdir");
        std::fs::write(sub.join("a.heif"), b"x").expect("write");

        let found = scan(&[dir.path().to_path_buf()], None);
        assert_eq!(found.files.len(), 1);
        assert_eq!(found.files[0].rel, PathBuf::from("trip").join("a.heif"));
    }

    #[test]
    fn skips_the_output_folder() {
        let dir = tempfile::tempdir().expect("temp dir");
        let out = dir.path().join("out");
        std::fs::create_dir(&out).expect("mkdir");
        std::fs::write(dir.path().join("a.heic"), b"x").expect("write");
        std::fs::write(out.join("b.heic"), b"x").expect("write");

        let found = scan(&[dir.path().to_path_buf()], Some(&out));
        assert_eq!(found.files.len(), 1);
        assert_eq!(found.files[0].rel, PathBuf::from("a.heic"));
    }
}
