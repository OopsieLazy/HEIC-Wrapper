//! Where files go, and how their names are made safe.
//!
//! Two rules drive everything here:
//!
//! 1. Output lives under one batch folder on the Desktop. Nothing is written
//!    next to the originals, and nothing can climb out of the batch folder.
//! 2. A name from a phone is untrusted. It may contain `..`, slashes, control
//!    characters, or a Windows device name. We neutralise all of it instead of
//!    trusting the client.

use crate::{CoreError, Result};
use jiff::ZonedDateTime;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The folder that holds every batch: `Desktop/HEIC Converted`.
///
/// `dirs::desktop_dir()` is the correct call on Windows and on Linux desktops
/// that follow XDG. If it returns nothing (bare Linux server), fall back to
/// `~/Desktop`, which is what a user would expect.
pub fn output_root() -> Result<PathBuf> {
    if let Some(desktop) = dirs::desktop_dir() {
        return Ok(desktop.join("HEIC Converted"));
    }
    if let Some(home) = dirs::home_dir() {
        return Ok(home.join("Desktop").join("HEIC Converted"));
    }
    Err(CoreError::NoDesktop)
}

/// Create a new timestamped batch folder under `root`.
///
/// Name shape: `2026-12-10_1432`. If a batch with the same minute already
/// exists, use `2026-12-10_1432-2`, then `-3`, and so on. We never reuse a
/// batch folder, because a reused folder would mix two runs.
pub fn create_batch_dir(root: &Path) -> Result<PathBuf> {
    fs::create_dir_all(root).map_err(|source| CoreError::Write {
        path: root.to_path_buf(),
        source,
    })?;

    let stamp = ZonedDateTime::now().strftime("%Y-%m-%d_%H%M").to_string();
    let mut candidate = root.join(&stamp);
    let mut suffix = 2;
    while candidate.exists() {
        candidate = root.join(format!("{stamp}-{suffix}"));
        suffix += 1;
    }

    fs::create_dir(&candidate).map_err(|source| CoreError::Write {
        path: candidate.clone(),
        source,
    })?;
    Ok(candidate)
}

/// Turn an arbitrary file stem into a safe, boring filename.
///
/// - `\ / : * ? " < > |` and control characters become `_` (Windows forbids them).
/// - Trailing dots and spaces are removed (Windows silently drops them, which
///   would make two different names collide).
/// - The stem is capped at 120 characters so the full path stays under the
///   Windows 260-character limit for normal use.
/// - An empty result becomes `image`.
/// - Windows device names (`CON`, `NUL`, `COM1`…) get a `_` prefix, because
///   creating a file called `NUL.jpg` fails or misbehaves on Windows.
pub fn sanitize_stem(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let forbidden =
            matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || ch.is_control();
        cleaned.push(if forbidden { '_' } else { ch });
    }

    let trimmed = cleaned.trim_end_matches(['.', ' ']);
    let mut stem: String = trimmed.chars().take(120).collect();
    if stem.is_empty() {
        stem.push_str("image");
    }
    if is_reserved_name(&stem) {
        stem.insert(0, '_');
    }
    stem
}

/// True for names Windows reserves for devices.
fn is_reserved_name(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    // COM1..COM9 and LPT1..LPT9. COM0 is not reserved.
    if let Some(rest) = upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"))
    {
        return rest.len() == 1 && matches!(rest.as_bytes()[0], b'1'..=b'9');
    }
    false
}

/// Pick a name that is not already used in this batch.
///
/// `used` holds lowercase names so `IMG_1.jpg` and `img_1.JPG` cannot both be
/// created on a case-insensitive filesystem (Windows and default macOS).
/// Collisions become `stem_2.jpg`, `stem_3.jpg`.
pub fn unique_target(
    dir: &Path,
    stem: &str,
    extension: &str,
    used: &mut HashSet<String>,
) -> PathBuf {
    let mut counter = 1;
    loop {
        let name = if counter == 1 {
            format!("{stem}.{extension}")
        } else {
            format!("{stem}_{counter}.{extension}")
        };
        let key = name.to_ascii_lowercase();
        let path = dir.join(&name);
        // `used` catches duplicates inside this batch. `exists` catches files
        // already on disk when the caller pointed us at an existing folder.
        if !used.contains(&key) && !path.exists() {
            used.insert(key);
            return path;
        }
        counter += 1;
    }
}

/// Make sure `path` still sits inside `base`.
///
/// This is a lexical check by design: the target does not exist yet, so we
/// cannot canonicalise it. `Path::starts_with` alone is not enough — it treats
/// `..` as an ordinary component, so `/batch/../secret.jpg` still "starts with"
/// `/batch`. We strip the base and require every remaining component to be a
/// normal name.
pub fn ensure_within(base: &Path, path: &Path) -> Result<()> {
    let Ok(rest) = path.strip_prefix(base) else {
        return Err(CoreError::UnsafePath(path.to_path_buf()));
    };
    if rest
        .components()
        .all(|component| matches!(component, std::path::Component::Normal(_)))
    {
        Ok(())
    } else {
        Err(CoreError::UnsafePath(path.to_path_buf()))
    }
}

/// Write `bytes` to `target` through a `.part` file.
///
/// A crash can leave `IMG_1.jpg.part`, never a half-written `IMG_1.jpg`. On
/// Windows a plain rename fails when the target exists, so on `AlreadyExists`
/// or `PermissionDenied` we remove the old file and try once more. On Unix the
/// rename replaces it atomically.
pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| CoreError::UnsafePath(target.into()))?;
    fs::create_dir_all(parent).map_err(|source| CoreError::Write {
        path: parent.to_path_buf(),
        source,
    })?;

    let mut part_name = target.as_os_str().to_os_string();
    part_name.push(".part");
    let part = PathBuf::from(part_name);

    let mut file = fs::File::create(&part).map_err(|source| CoreError::Write {
        path: part.clone(),
        source,
    })?;
    use std::io::Write;
    if let Err(source) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        let _ = fs::remove_file(&part);
        return Err(CoreError::Write { path: part, source });
    }
    drop(file);

    match fs::rename(&part, target) {
        Ok(()) => Ok(()),
        Err(first) if first.kind() == io::ErrorKind::AlreadyExists => retry_replace(&part, target),
        // Windows reports PermissionDenied when the destination is an existing
        // file opened by another program, or when it is read-only.
        Err(first) if first.kind() == io::ErrorKind::PermissionDenied => {
            retry_replace(&part, target)
        }
        Err(source) => {
            let _ = fs::remove_file(&part);
            Err(CoreError::Write {
                path: target.to_path_buf(),
                source,
            })
        }
    }
}

/// Second attempt at replacing an existing file on Windows.
fn retry_replace(part: &Path, target: &Path) -> Result<()> {
    let remove = fs::remove_file(target);
    if let Err(source) = remove {
        if source.kind() != io::ErrorKind::NotFound {
            let _ = fs::remove_file(part);
            return Err(CoreError::Write {
                path: target.to_path_buf(),
                source,
            });
        }
    }
    fs::rename(part, target).map_err(|source| {
        let _ = fs::remove_file(part);
        CoreError::Write {
            path: target.to_path_buf(),
            source,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_forbidden_characters() {
        assert_eq!(
            sanitize_stem("a/b\\c:d*e?f\"g<h>i|j"),
            "a_b_c_d_e_f_g_h_i_j"
        );
    }

    #[test]
    fn strips_trailing_dots_and_spaces() {
        assert_eq!(sanitize_stem("photo...   "), "photo");
    }

    #[test]
    fn falls_back_to_image() {
        assert_eq!(sanitize_stem("..."), "image");
        assert_eq!(sanitize_stem(""), "image");
    }

    #[test]
    fn escapes_reserved_names() {
        assert_eq!(sanitize_stem("CON"), "_CON");
        assert_eq!(sanitize_stem("com7"), "_com7");
        assert_eq!(sanitize_stem("COM0"), "COM0");
        assert_eq!(sanitize_stem("console"), "console");
    }

    #[test]
    fn caps_length() {
        let long = "x".repeat(300);
        assert_eq!(sanitize_stem(&long).chars().count(), 120);
    }

    #[test]
    fn makes_collisions_unique() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut used = HashSet::new();
        let first = unique_target(dir.path(), "IMG_1", "jpg", &mut used);
        let second = unique_target(dir.path(), "IMG_1", "jpg", &mut used);
        let third = unique_target(dir.path(), "img_1", "jpg", &mut used);
        assert_eq!(first.file_name().unwrap(), "IMG_1.jpg");
        assert_eq!(second.file_name().unwrap(), "IMG_1_2.jpg");
        assert_eq!(third.file_name().unwrap(), "img_1_3.jpg");
    }

    #[test]
    fn rejects_escape() {
        let base = Path::new("/tmp/batch");
        assert!(ensure_within(base, Path::new("/tmp/batch/a.jpg")).is_ok());
        assert!(ensure_within(base, Path::new("/tmp/batch/../secret.jpg")).is_err());
    }
}
