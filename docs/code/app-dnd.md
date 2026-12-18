# `app/src-tauri/src/dnd.rs` — native drag-out command

## What this file is

The small Rust boundary between the results list and the operating system's file drag.
The page calls `invoke("start_drag", { paths: [target] })`; this module checks the paths,
then hands them to the `drag` crate in **copy** mode (ADR-0012).

No conversion or path building happens here. The target path comes from the finished
conversion report, and `S` / `C` / `Open` stay as the fallbacks when a platform or session
cannot drag.

## Constants (lines 14–20)

- **`MAX_DRAG_FILES = 20`** — the UI drags one row, but the command is bounded anyway.
  If a bug or injected script passes thousands of paths, the count check rejects them
  before any filesystem stat.
- **`DRAG_ICON = include_bytes!("../icons/64x64.png")`** — the small preview image under
  the cursor. Compiling it into the binary means drag-out reads no icon from disk at
  runtime. The PNG path is relative to `src/dnd.rs`, so it resolves to
  `app/src-tauri/icons/64x64.png`.

## `validate_drag_paths` (lines 22–52)

```rust
fn validate_drag_paths(paths: Vec<String>) -> Result<Vec<PathBuf>, String>
```

Takes the raw strings from JavaScript and returns `PathBuf`s only after every check:

1. **Empty list** → readable error, not a no-op drag.
2. **More than `MAX_DRAG_FILES`** → error before touching the disk. The error is built
   with `format!` only from the constant; no user text goes into it.
3. **Loop over every path**:
   - `check_path_text(&raw)?` — reuses the helper from `lib.rs`. It rejects an empty
     string, `"` and control characters (including NUL and newlines), which is the same
     rule used before `explorer` / `xdg-open` in `reveal` and `open_folder`.
   - `PathBuf::from(&raw)` then `is_absolute()` — a relative path would be resolved
     against the app's working directory, which is not what the user saw in the row.
   - `std::fs::metadata(&candidate)` — the file must exist. The `?` maps the I/O error
     into a readable message.
   - `metadata.is_file()` — reject a directory or device. Only a converted image is
     meant to leave the list.
   - `checked.push(candidate)` — keep the original absolute path (not canonicalized), so
     a normal `C:\Users\...\photo.jpg` reaches the shell.
4. Returns the checked list. Any failure returns one error string; the whole drag is
   refused rather than silently dropping half the selection.

`metadata` follows a symlink. That is fine here: the page supplies output paths from
`core`, and the user initiated the drag. There is no untrusted remote input on this
command.

## `start_drag` (lines 54–85)

```rust
#[tauri::command]
pub fn start_drag<R: Runtime>(
    window: tauri::WebviewWindow<R>,
    paths: Vec<String>,
) -> Result<(), String>
```

`#[tauri::command]` exposes the function through the allow-list in `lib.rs`. Tauri
injects the current window; JS only sends `paths`.

- **`validate_drag_paths(paths)?`** — refuses bad input before the OS sees it.
- **`DragItem::Files(files)`** — the `drag` crate's file-drag item.
- **`Image::Raw(DRAG_ICON.to_vec())`** — the PNG bytes for the cursor preview. The
  copy is cheap (a few KB) and makes the slice owned as the API expects.
- **`Options { mode: DragMode::Copy, ..Default::default() }`** — the important line.
  Copy means the drop target gets a copy and the batch folder keeps its file. Move mode
  was rejected in ADR-0009 because a mistaken drop would delete the only output copy.
- **Linux branch (`cfg(target_os = "linux")`)** — `drag`'s GTK backend wants a
  `gtk::ApplicationWindow`; Tauri exposes it through `window.gtk_window()`. If that
  fails, return a readable error.
- **Other branch** — on Windows `WebviewWindow` implements `raw-window-handle`'s
  `HasWindowHandle`, so `drag::start_drag` is called with `&window` directly. The same
  signature also covers macOS if the app ever targets it.
- **Callback `|_, _| {}`** — the drag result is not needed by the UI: a successful copy
  appears in the OS, a cancelled drag changes nothing, and the batch copy always stays.
- **`map_err(|error| error.to_string())`** — any OLE/GTK startup failure becomes a
  string the page can toast. The drag itself runs inside the OS modal loop on Windows.

## Tests (lines 87–153)

All six tests call `validate_drag_paths` directly; no window or desktop is needed.

| Test | What it proves |
| --- | --- |
| `empty_drag_list_is_rejected` | an empty selection never reaches the OS |
| `too_many_paths_are_rejected_before_any_stat` | the 20-file cap runs before metadata |
| `relative_paths_are_rejected` | `photo.jpg` is refused as non-absolute |
| `quotes_controls_and_missing_files_are_rejected` | quote/newline/missing path errors |
| `directories_are_rejected` | a folder is not a draggable result |
| `an_existing_absolute_file_is_accepted` | a real temp file passes and keeps its path |

`temp_file` creates a file under the OS temp directory with the process id in the folder
name so parallel test runs cannot collide. On Windows it strips the `\\?\` prefix from
`canonicalize`, because the test is modelling the normal path the page passes, not the
verbatim form. The test removes its folder at the end.

## Lines worth pausing on

- **`check_path_text(&raw)?`** — reusing the file-manager validator keeps one rule for
  every path that reaches an OS API.
- **`is_absolute()` + `is_file()`** — the two properties the drag crate relies on.
- **`DragMode::Copy`** — the safety choice from ADR-0009.
- **`include_bytes!`** — the preview icon cannot be swapped by editing a file beside the
  exe.
- **`#[cfg(target_os = "linux")]`** — Linux needs the GTK window; Windows takes the
  window handle directly.
