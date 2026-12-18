//! Native drag-out for converted result rows (ADR-0009, ADR-0012).
//!
//! The page only sends target paths it received from a finished conversion,
//! but this module still checks them before handing anything to the OS: paths
//! must be non-empty, bounded in count, absolute, existing regular files, and
//! free of quotes or control characters. The drag is copy-only so a bad drop
//! can never remove the batch copy.

use std::path::PathBuf;
use tauri::Runtime;

use crate::check_path_text;

/// Most files one drag may carry. The UI drags one row, but the command is
/// bounded anyway so a buggy page cannot ask the shell to stat an unbounded
/// list.
const MAX_DRAG_FILES: usize = 20;

/// The preview icon shown under the cursor while dragging.
const DRAG_ICON: &[u8] = include_bytes!("../icons/64x64.png");

/// Validate the paths the page wants to drag.
///
/// Every path must already be a real file. The page gets these from the
/// conversion report, so this is defence in depth against a compromised or
/// buggy webview passing a directory, a relative path, or shell-looking text.
fn validate_drag_paths(paths: Vec<String>) -> Result<Vec<PathBuf>, String> {
    if paths.is_empty() {
        return Err("no files were selected to drag".to_string());
    }
    if paths.len() > MAX_DRAG_FILES {
        return Err(format!(
            "too many files to drag at once (limit {MAX_DRAG_FILES})"
        ));
    }

    let mut checked = Vec::with_capacity(paths.len());
    for raw in paths {
        check_path_text(&raw)?;
        let candidate = PathBuf::from(&raw);
        if !candidate.is_absolute() {
            return Err("drag path must be absolute".to_string());
        }
        let metadata = std::fs::metadata(&candidate)
            .map_err(|error| format!("drag path not found: {error}"))?;
        if !metadata.is_file() {
            return Err("only converted files can be dragged".to_string());
        }
        checked.push(candidate);
    }
    Ok(checked)
}

/// Start an operating-system drag for the given converted files.
///
/// Copy mode means the drop target receives a copy and the batch folder keeps
/// its file. The preview icon is compiled into the binary, so drag-out adds no
/// runtime file read.
#[tauri::command]
pub fn start_drag<R: Runtime>(
    window: tauri::WebviewWindow<R>,
    paths: Vec<String>,
) -> Result<(), String> {
    let files = validate_drag_paths(paths)?;
    let item = drag::DragItem::Files(files);
    let icon = drag::Image::Raw(DRAG_ICON.to_vec());
    let options = drag::Options {
        mode: drag::DragMode::Copy,
        ..drag::Options::default()
    };

    #[cfg(target_os = "linux")]
    {
        let gtk_window = window
            .gtk_window()
            .map_err(|error| format!("could not reach the window for dragging: {error}"))?;
        drag::start_drag(&gtk_window, item, icon, |_, _| {}, options)
            .map_err(|error| error.to_string())
    }

    #[cfg(not(target_os = "linux"))]
    {
        drag::start_drag(&window, item, icon, |_, _| {}, options).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "dropstation-dnd-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let file = dir.join("photo.jpg");
        fs::write(&file, b"jpeg").expect("write temp file");
        let absolute = fs::canonicalize(&file).expect("canonicalize temp file");
        let absolute = if cfg!(windows) {
            // Strip the verbatim prefix so the test string looks like a normal path.
            let text = absolute.to_string_lossy();
            PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
        } else {
            absolute
        };
        absolute
    }

    #[test]
    fn empty_drag_list_is_rejected() {
        assert!(validate_drag_paths(Vec::new()).is_err());
    }

    #[test]
    fn too_many_paths_are_rejected_before_any_stat() {
        let paths = vec!["Z:\\does-not-exist.jpg".to_string(); MAX_DRAG_FILES + 1];
        let error = validate_drag_paths(paths).unwrap_err();
        assert!(error.contains("limit"));
    }

    #[test]
    fn relative_paths_are_rejected() {
        let error = validate_drag_paths(vec!["photo.jpg".to_string()]).unwrap_err();
        assert!(error.contains("absolute"));
    }

    #[test]
    fn quotes_controls_and_missing_files_are_rejected() {
        assert!(validate_drag_paths(vec!["C:\\a\\\"b.jpg".to_string()]).is_err());
        assert!(validate_drag_paths(vec!["C:\\a\nb.jpg".to_string()]).is_err());
        assert!(validate_drag_paths(vec!["C:\\a\\missing.jpg".to_string()]).is_err());
    }

    #[test]
    fn directories_are_rejected() {
        let manifest = env!("CARGO_MANIFEST_DIR");
        let error = validate_drag_paths(vec![manifest.to_string()]).unwrap_err();
        assert!(error.contains("files"));
    }

    #[test]
    fn an_existing_absolute_file_is_accepted() {
        let file = temp_file("ok");
        let parent = file.parent().expect("temp parent").to_path_buf();
        let raw = file.display().to_string();
        let checked = validate_drag_paths(vec![raw]).expect("file is draggable");
        assert_eq!(checked.len(), 1);
        let _ = fs::remove_dir_all(parent);
    }
}
