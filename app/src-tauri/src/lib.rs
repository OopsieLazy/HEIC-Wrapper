//! Tauri shell around the conversion core.
//!
//! The window never re-implements conversion. It collects paths, fills a
//! [`ConvertOptions`], calls [`heic_drop_core::convert_batch`] on a blocking
//! thread, and streams one progress event per finished file back to the page.

use heic_drop_core::paths;
use heic_drop_core::{BatchReport, ConvertOptions, FileOutcome, OutputFormat, Status};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Wry};

mod dnd;
mod lan;

/// Everything the page sends for one conversion.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConvertRequest {
    inputs: Vec<String>,
    out_root: Option<String>,
    format: String,
    quality: u8,
    overwrite: bool,
}

/// One file, in the shape the list draws.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileOutcomeDto {
    source: String,
    target: Option<String>,
    status: &'static str,
    message: Option<String>,
    bytes_in: u64,
    bytes_out: u64,
    elapsed_ms: u64,
}

/// The whole batch, in the shape the summary draws.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchReportDto {
    batch_dir: String,
    files: Vec<FileOutcomeDto>,
    elapsed_ms: u64,
    videos: usize,
    unreadable: usize,
    converted: usize,
    skipped: usize,
    failed: usize,
    bytes_out: u64,
}

/// One live progress tick.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressDto {
    done: usize,
    total: usize,
    source: String,
    name: String,
    status: &'static str,
}

/// Short status word shared by the list and the progress bar.
fn status_str(status: Status) -> &'static str {
    match status {
        Status::Ok => "ok",
        Status::Skipped => "skipped",
        Status::Error => "error",
    }
}

impl From<FileOutcome> for FileOutcomeDto {
    fn from(file: FileOutcome) -> Self {
        Self {
            source: file.source.display().to_string(),
            target: file.target.map(|path| path.display().to_string()),
            status: status_str(file.status),
            message: file.message,
            bytes_in: file.bytes_in,
            bytes_out: file.bytes_out,
            elapsed_ms: file.elapsed.as_millis() as u64,
        }
    }
}

impl From<BatchReport> for BatchReportDto {
    fn from(report: BatchReport) -> Self {
        // Read every aggregate before `files` is moved.
        let converted = report.converted();
        let skipped = report.skipped();
        let failed = report.failed();
        let bytes_out = report.bytes_out();
        let elapsed_ms = report.elapsed.as_millis() as u64;

        Self {
            batch_dir: report.batch_dir.display().to_string(),
            files: report.files.into_iter().map(FileOutcomeDto::from).collect(),
            elapsed_ms,
            videos: report.videos,
            unreadable: report.unreadable,
            converted,
            skipped,
            failed,
            bytes_out,
        }
    }
}

/// Resolve `Desktop/HEIC Converted`, or a sensible fallback on Linux.
#[tauri::command]
fn default_output_root() -> Result<String, String> {
    paths::output_root()
        .map(|path| path.display().to_string())
        .map_err(|error| error.to_string())
}

/// Convert every path the page collected.
///
/// Runs on a blocking thread so the window stays responsive, and emits
/// `convert-progress` once per finished file.
#[tauri::command]
async fn convert(app: AppHandle, request: ConvertRequest) -> Result<BatchReportDto, String> {
    if request.inputs.is_empty() {
        return Err("no files or folders were selected".to_string());
    }

    let format = OutputFormat::parse(&request.format)
        .ok_or_else(|| format!("unknown output format: {}", request.format))?;

    let options = ConvertOptions {
        format,
        quality: request.quality,
        overwrite: request.overwrite,
        ..ConvertOptions::default()
    };

    let inputs: Vec<PathBuf> = request.inputs.into_iter().map(PathBuf::from).collect();
    let out_root = match request.out_root {
        Some(root) if !root.trim().is_empty() => PathBuf::from(root),
        _ => paths::output_root().map_err(|error| error.to_string())?,
    };

    let report = tauri::async_runtime::spawn_blocking(move || {
        heic_drop_core::convert_batch(&inputs, &out_root, &options, move |progress| {
            let payload = ProgressDto {
                done: progress.done,
                total: progress.total,
                name: progress
                    .source
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                source: progress.source.display().to_string(),
                status: status_str(progress.status),
            };
            let _ = app.emit("convert-progress", payload);
        })
    })
    .await
    .map_err(|error| format!("conversion task failed: {error}"))?
    .map_err(|error| error.to_string())?;

    Ok(report.into())
}

/// Reject a path string that must never reach a file-manager argument.
///
/// Windows file names cannot contain `"` or control characters, and a path
/// coming from the page should already exist on disk. Checking both before
/// launching `explorer` or `xdg-open` closes argument-injection paths.
pub(crate) fn check_path_text(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("no path was given".to_string());
    }
    if path.chars().any(|c| c.is_control() || c == '"') {
        return Err("that path contains characters that cannot be opened safely".to_string());
    }
    Ok(())
}

/// Validate the path text and make sure it exists before handing it to the OS.
fn existing_path(path: &str) -> Result<PathBuf, String> {
    check_path_text(path)?;
    let candidate = PathBuf::from(path);
    std::fs::metadata(&candidate).map_err(|error| format!("path not found: {error}"))?;
    Ok(candidate)
}

/// Show `path` in the platform file manager.
#[tauri::command]
fn reveal(path: String) -> Result<(), String> {
    let checked = existing_path(&path)?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let shown = checked.to_string_lossy();
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{shown}\""))
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(target_os = "linux")]
    {
        let parent = checked
            .parent()
            .ok_or_else(|| "that file has no parent folder".to_string())?;
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = checked;
        Err("revealing files is not supported on this platform".to_string())
    }
}

/// Open a folder in the platform file manager.
#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    let checked = existing_path(&path)?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let shown = checked.to_string_lossy();
        std::process::Command::new("explorer")
            .raw_arg(format!("\"{shown}\""))
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&checked)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = checked;
        Err("opening folders is not supported on this platform".to_string())
    }
}

/// Put text on the system clipboard.
#[tauri::command]
fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    app.clipboard()
        .write_text(text)
        .map_err(|error| error.to_string())
}

/// The settings the page sends when it opens the title-bar menu.
///
/// The menu is rebuilt on every open. That keeps check marks honest without
/// keeping a second copy of the settings inside Rust: the page owns them, and
/// localStorage is the only store.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MenuState {
    format: String,
    quality: u8,
    display: usize,
    displays: usize,
    corner: String,
    save_default: bool,
    save_label: Option<String>,
    overwrite: bool,
    open_when_done: bool,
    phone_auto: bool,
    phone_on: bool,
    can_convert: bool,
    has_inputs: bool,
}

/// One checked item in a submenu.
fn check(
    window: &tauri::Window,
    id: &str,
    text: &str,
    checked: bool,
) -> tauri::Result<CheckMenuItem<Wry>> {
    CheckMenuItem::with_id(window, id, text, true, checked, None::<&str>)
}

/// Build the native popup menu from the page's current state.
///
/// It is native on purpose. A DOM menu cannot draw outside the webview, so a
/// submenu would be clipped by the 300 px window. A native popup can extend
/// over the whole desktop.
fn build_menu(window: &tauri::Window, state: &MenuState) -> tauri::Result<Menu<Wry>> {
    let phone_label = if state.phone_on {
        "Phone upload: on"
    } else {
        "Phone upload: off"
    };

    // ---- top actions ----
    let phone = MenuItem::with_id(window, "phone", phone_label, true, None::<&str>)?;
    let files = MenuItem::with_id(window, "files", "Add photos…", true, None::<&str>)?;
    let folder = MenuItem::with_id(window, "folder", "Add folder…", true, None::<&str>)?;

    // ---- format ----
    let formats = [
        check(window, "format:jpeg", "JPEG", state.format == "jpeg")?,
        check(window, "format:webp", "WebP", state.format == "webp")?,
        check(window, "format:png", "PNG", state.format == "png")?,
    ];
    let format_menu = Submenu::with_items(
        window,
        "Format",
        true,
        &[&formats[0], &formats[1], &formats[2]],
    )?;

    // ---- quality ----
    let values = [100u8, 95, 90, 85, 80];
    let mut qualities = Vec::new();
    for value in values {
        qualities.push(check(
            window,
            &format!("quality:{value}"),
            &value.to_string(),
            state.quality == value,
        )?);
    }
    let quality_refs: Vec<&dyn IsMenuItem<Wry>> = qualities
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let quality_menu = Submenu::with_items(window, "Quality (JPEG)", true, &quality_refs)?;

    // ---- display ----
    let count = state.displays.clamp(1, 8);
    let mut displays = Vec::new();
    for index in 0..count {
        displays.push(check(
            window,
            &format!("display:{index}"),
            &format!("Display {}", index + 1),
            state.display == index,
        )?);
    }
    let display_refs: Vec<&dyn IsMenuItem<Wry>> = displays
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let display_menu = Submenu::with_items(window, "Display", true, &display_refs)?;

    // ---- corner ----
    let corners = [
        ("bottom-right", "Bottom right"),
        ("bottom-left", "Bottom left"),
        ("top-right", "Top right"),
        ("top-left", "Top left"),
    ];
    let mut corner_items = Vec::new();
    for (id, label) in corners {
        corner_items.push(check(
            window,
            &format!("corner:{id}"),
            label,
            state.corner == id,
        )?);
    }
    let corner_refs: Vec<&dyn IsMenuItem<Wry>> = corner_items
        .iter()
        .map(|item| item as &dyn IsMenuItem<Wry>)
        .collect();
    let corner_menu = Submenu::with_items(window, "Corner", true, &corner_refs)?;

    // ---- save location ----
    let save_default = check(
        window,
        "save:default",
        "Desktop / HEIC Converted",
        state.save_default,
    )?;
    let save_choose =
        MenuItem::with_id(window, "save:choose", "Choose folder…", true, None::<&str>)?;
    let save_custom = match &state.save_label {
        Some(label) => Some(check(
            window,
            "save:custom",
            &format!("Current: {label}"),
            !state.save_default,
        )?),
        None => None,
    };
    let mut save_refs: Vec<&dyn IsMenuItem<Wry>> = vec![&save_default, &save_choose];
    if let Some(item) = &save_custom {
        save_refs.insert(1, item);
    }
    let save_menu = Submenu::with_items(window, "Save to", true, &save_refs)?;

    // ---- settings ----
    let overwrite = check(
        window,
        "settings:overwrite",
        "Overwrite existing files",
        state.overwrite,
    )?;
    let open_when_done = check(
        window,
        "settings:open",
        "Open folder when done",
        state.open_when_done,
    )?;
    let phone_auto = check(
        window,
        "settings:phone-auto",
        "Convert phone sends automatically",
        state.phone_auto,
    )?;
    let settings_menu = Submenu::with_items(
        window,
        "Settings",
        true,
        &[&overwrite, &open_when_done, &phone_auto],
    )?;

    // ---- bottom actions ----
    let convert = MenuItem::with_id(
        window,
        "convert",
        "Convert now",
        state.can_convert,
        None::<&str>,
    )?;
    let clear = MenuItem::with_id(
        window,
        "clear",
        "Clear list",
        state.has_inputs,
        None::<&str>,
    )?;
    let about_label = format!("About Drop Station {}", env!("CARGO_PKG_VERSION"));
    let about = MenuItem::with_id(window, "about", about_label, true, None::<&str>)?;
    let quit = MenuItem::with_id(window, "quit", "Quit Drop Station", true, None::<&str>)?;

    let after_phone = PredefinedMenuItem::separator(window)?;
    let after_inputs = PredefinedMenuItem::separator(window)?;
    let after_layout = PredefinedMenuItem::separator(window)?;
    let after_actions = PredefinedMenuItem::separator(window)?;
    let before_quit = PredefinedMenuItem::separator(window)?;

    let items: Vec<&dyn IsMenuItem<Wry>> = vec![
        &phone,
        &after_phone,
        &files,
        &folder,
        &after_inputs,
        &format_menu,
        &quality_menu,
        &after_layout,
        &display_menu,
        &corner_menu,
        &save_menu,
        &settings_menu,
        &after_actions,
        &convert,
        &clear,
        &about,
        &before_quit,
        &quit,
    ];

    Menu::with_items(window, &items)
}

/// Show the native menu at the cursor.
///
/// The page calls this from a `contextmenu` handler on the title bar, from the
/// `⋮` button, and from the footer summary button.
#[tauri::command]
fn show_menu(window: tauri::Window, state: MenuState) -> Result<(), String> {
    let menu = build_menu(&window, &state).map_err(|error| error.to_string())?;
    window.popup_menu(&menu).map_err(|error| error.to_string())
}

/// Gap between the window and the screen edge, in logical pixels.
const SCREEN_MARGIN: f64 = 16.0;

/// Pick a monitor for a saved index. An unplugged display falls back to the
/// first one so the window still appears where the user can see it.
fn monitor_index(saved: usize, count: usize) -> usize {
    if count == 0 {
        0
    } else if saved < count {
        saved
    } else {
        0
    }
}

/// Park the window in a corner of one monitor.
///
/// `monitor` is an index into the list of connected displays. Out-of-range
/// values fall back to the first display, so a saved choice keeps working
/// after a screen is unplugged.
fn place_on_monitor(
    window: &tauri::WebviewWindow,
    monitor: usize,
    corner: &str,
) -> Result<usize, String> {
    let monitors = window
        .available_monitors()
        .map_err(|error| error.to_string())?;
    let count = monitors.len();
    if count == 0 {
        return Ok(0);
    }

    let target = &monitors[monitor_index(monitor, count)];
    let scale = target.scale_factor();
    let size = window.outer_size().map_err(|error| error.to_string())?;
    // Work area, not full bounds: keeps the panel above the Windows taskbar
    // and above Linux panels that reserve space.
    let area = target.work_area();
    let screen = area.size;
    let margin = (SCREEN_MARGIN * scale).round() as i32;
    let left = area.position.x + margin;
    let top = area.position.y + margin;
    let right = area.position.x + screen.width as i32 - size.width as i32 - margin;
    let bottom = area.position.y + screen.height as i32 - size.height as i32 - margin;

    let (x, y) = match corner {
        "top-left" => (left, top),
        "top-right" => (right, top),
        "bottom-left" => (left, bottom),
        _ => (right, bottom),
    };

    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|error| error.to_string())?;
    Ok(count)
}

/// Move the window to a corner of a display and report how many exist.
#[tauri::command]
fn place_window(
    window: tauri::WebviewWindow,
    monitor: usize,
    corner: String,
) -> Result<usize, String> {
    place_on_monitor(&window, monitor, &corner)
}

/// Start the desktop app.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // A second launch focuses the window that is already running
            // instead of fighting over port 80 and the upload folder.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(lan::LanState::default())
        .on_menu_event(|app, event| {
            let id = event.id.0.clone();
            // Quit is the one action Rust can finish on its own. Everything
            // else belongs to the page, which owns the settings and the list.
            if id == "quit" {
                app.exit(0);
                return;
            }
            if id == "about" {
                use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
                let version = env!("CARGO_PKG_VERSION");
                app.dialog()
                    .message(format!(
                        "Drop Station {version}\n\nLocal HEIC to JPEG, WebP and PNG conversion \
                         for Windows and Linux.\nNo cloud, no telemetry. MIT licence."
                    ))
                    .title("About Drop Station")
                    .kind(MessageDialogKind::Info)
                    .show(|_| {});
                return;
            }
            let _ = app.emit("menu-action", id);
        })
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = place_on_monitor(&window, 0, "bottom-right");
                let _ = window.show();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            default_output_root,
            convert,
            reveal,
            open_folder,
            copy_text,
            place_window,
            show_menu,
            dnd::start_drag,
            lan::lan_start,
            lan::lan_stop
        ])
        .build(tauri::generate_context!())
        .expect("failed to build Drop Station")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                lan::cleanup_on_exit(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_text_rejects_quotes_controls_and_empty() {
        assert!(check_path_text("").is_err());
        assert!(check_path_text("C:\\Users\\a\\\"b").is_err());
        assert!(check_path_text("C:\\Users\\a\nb").is_err());
        assert!(check_path_text("C:\\Users\\a\0b").is_err());
        assert!(check_path_text("C:\\Users\\a\\photo.jpg").is_ok());
    }

    #[test]
    fn existing_path_requires_a_real_path() {
        let manifest = env!("CARGO_MANIFEST_DIR");
        assert!(existing_path(manifest).is_ok());
        assert!(existing_path(&format!("{manifest}\\definitely-missing-file")).is_err());
        assert!(existing_path("\"C:\\Windows\"").is_err());
    }

    #[test]
    fn monitor_index_falls_back_to_first_display() {
        assert_eq!(monitor_index(0, 3), 0);
        assert_eq!(monitor_index(2, 3), 2);
        assert_eq!(monitor_index(3, 3), 0);
        assert_eq!(monitor_index(0, 0), 0);
    }
}
