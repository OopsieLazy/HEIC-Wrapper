//! Tauri shell around the conversion core.
//!
//! The window never re-implements conversion. It collects paths, fills a
//! [`ConvertOptions`], calls [`heic_drop_core::convert_batch`] on a blocking
//! thread, and streams one progress event per finished file back to the page.

use heic_drop_core::paths;
use heic_drop_core::{BatchReport, ConvertOptions, FileOutcome, OutputFormat, Status};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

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

/// Show `path` in the platform file manager.
#[tauri::command]
fn reveal(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{path}\""))
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(target_os = "linux")]
    {
        let parent = std::path::Path::new(&path)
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
        let _ = path;
        Err("revealing files is not supported on this platform".to_string())
    }
}

/// Open a folder in the platform file manager.
#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .raw_arg(format!("\"{path}\""))
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = path;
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

/// Gap between the window and the screen edge, in logical pixels.
const SCREEN_MARGIN: f64 = 16.0;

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

    let target = &monitors[monitor.min(count - 1)];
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
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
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
            place_window
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Drop Station");
}
