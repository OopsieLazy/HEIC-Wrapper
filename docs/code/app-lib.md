# `app/src-tauri/src/lib.rs` — the Tauri shell

## What this file is

The bridge between the page and `core/`. It does four jobs:

1. **Commands** the page can call: convert, place the window, reveal a file, open a folder,
   copy text, show the menu. Native drag-out lives in `dnd.rs`; `lib.rs` only declares
   `mod dnd`, shares `check_path_text` (`pub(crate)`), and registers `dnd::start_drag` in
   the invoke handler.
2. **Type conversion** between the core's Rust structs and the camelCase JSON the page
   expects.
3. **The native title-bar menu**, built fresh from the page's state on every open.
4. **Startup wiring**: plugins, managed state, the first placement, the handler list.

No HEIC logic lives here. `convert` is a thin wrapper around
`heic_drop_core::convert_batch`.

## The wire shapes

### `ConvertRequest` (lines 16–25)

```rust
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConvertRequest {
    inputs: Vec<String>,
    out_root: Option<String>,
    format: String,
    quality: u8,
    overwrite: bool,
}
```

- **`Deserialize`** — Tauri turns the JavaScript object into this struct.
- **`rename_all = "camelCase"`** — JS sends `outRoot`; Rust keeps `out_root`. One
  attribute avoids a naming mismatch in every field.
- **`out_root: Option<String>`** — `null`/missing means "use the Desktop default".
- **`format: String`**, not an enum — the page sends `"jpeg"`, and the core's
  `OutputFormat::parse` is the single place that decides what is valid.

### The DTOs (lines 27–64)

`FileOutcomeDto`, `BatchReportDto` and `ProgressDto` mirror the core's structs but:

- turn `PathBuf` into `String` (JSON has no path type),
- turn `Status` into `"ok" | "skipped" | "error"`,
- turn `Duration` into whole milliseconds,
- use camelCase for the page.

`status_str` (lines 66–73) is the one mapping. Keeping it in one function means the list
and the live progress rows cannot disagree about a status word.

`impl From<FileOutcome>` and `impl From<BatchReport>` (lines 75–110) do the conversion.
In `BatchReport` the aggregate methods (`converted()`, `skipped()`, `failed()`,
`bytes_out()`) are read **before** `report.files` is moved, because `files` is consumed by
`into_iter()`. Rust would reject reading the whole struct afterwards.

## Commands

### `default_output_root` (lines 112–118)

Returns the absolute path of `Desktop/HEIC Converted` (or the Linux fallback) so the page
can show it before the first conversion. All the platform logic is in
`core::paths::output_root`.

### `convert` (lines 120–167)

```rust
#[tauri::command]
async fn convert(app: AppHandle, request: ConvertRequest) -> Result<BatchReportDto, String>
```

- **`async` + `spawn_blocking`** — Tauri commands run on the async runtime. Conversion is
  CPU-heavy and synchronous, so it goes to a blocking thread; otherwise the window would
  freeze. `.await` returns the thread's result.
- **Empty check first** — returns a readable error instead of an empty batch.
- **`OutputFormat::parse`** — rejects an unknown format before any file is touched.
- **`..ConvertOptions::default()`** — keeps the core's limits, worker count and other
  defaults in one place; the shell only overrides what the user chose.
- **`out_root`** — a non-empty custom root wins, otherwise the Desktop default.
- **Progress callback** — `convert_batch` calls it once per finished file. The closure
  builds a `ProgressDto` and `app.emit("convert-progress", payload)`. The page listens
  for that event name.
- **Error mapping** — `?` on the join handle catches a panic in the worker; the second
  `?` turns a `CoreError` into a string the page can display.

`source` and `name` are both sent: `name` is what the row shows, `source` is the full path
used by "copy path" on an error row.

### `reveal` and `open_folder` (lines 169–228)

Both are `#[cfg]`-split per OS:

| OS | `reveal` | `open_folder` |
| --- | --- | --- |
| Windows | `explorer /select,"<path>"` via `raw_arg` | `explorer "<path>"` |
| Linux | `xdg-open <parent>` | `xdg-open <path>` |
| Other | error string | error string |

- **`raw_arg`** is the Windows-specific `CommandExt` method. It passes the argument
  without Rust's usual quoting, which matters because `explorer` expects the literal
  `/select,"C:\..."` form. The path is quoted inside the string, so a space in a folder
  name works.
- **Linux has no portable "select this file"** — `xdg-open` on the parent folder is the
  honest fallback.
- **`spawn`** rather than `output`: the file manager should not block the app.
- **The `not(any(...))` arm** keeps the file compiling on macOS even though the app only
  targets Windows and Linux today. The `let _ = path;` silences the unused warning.

### `copy_text` (lines 230–237)

Uses the clipboard plugin's `ClipboardExt`. One line to write, and the plugin handles the
platform clipboard quirks. The page calls this for a result path and for the phone link.

## The native menu

### Why Rust owns the menu

A submenu must be able to extend past the 300 px webview. HTML cannot paint outside its
window, so a DOM menu would be clipped. A native popup (`window.popup_menu`) can cover the
whole desktop.

The trade-off: the page owns the settings (`localStorage`), so it sends a snapshot to Rust
on every open. Rust keeps no second copy that could go stale.

### `MenuState` (lines 239–260)

One field per thing the menu needs to draw:

| Field | Used for |
| --- | --- |
| `format`, `quality` | check marks in Format / Quality |
| `display`, `displays` | how many `Display N` rows and which is checked |
| `corner` | check mark in Corner |
| `save_default`, `save_label` | Desktop check vs `Current: …` |
| `overwrite`, `open_when_done`, `phone_auto` | Settings checks |
| `phone_on` | "Phone upload: on/off" label |
| `can_convert`, `has_inputs` | enable/disable Convert and Clear |

`displays` is clamped again in `build_menu` (`1..=8`), so a bad number cannot create a
thousand menu rows.

### `check` (lines 262–270)

A tiny wrapper so every check item is created the same way:

```rust
CheckMenuItem::with_id(window, id, text, true, checked, None::<&str>)
```

The `true` is `enabled`; `None` is the accelerator. The `None::<&str>` type annotation is
needed because the parameter is generic.

### `build_menu` (lines 272–452)

Order of work:

1. `phone_label` — one string, on or off.
2. Top actions: `phone`, `files`, `folder`.
3. Each submenu builds a `Vec` of items **first**, then a `Vec<&dyn IsMenuItem<Wry>>` of
   references. The trait-object vectors are required because `Submenu::with_items` takes
   `&[&dyn IsMenuItem<R>]` and the concrete types differ (`CheckMenuItem`, `MenuItem`).
4. Separators (`PredefinedMenuItem::separator`) are created once and placed in the final
   `items` vector.
5. `Menu::with_items(window, &items)`.

The `save_custom` item exists only when a custom folder is set. It is inserted at index 1,
so the order is: Desktop, Current, Choose.

Why `format!` for ids (`format!("quality:{value}")`): one stable prefix plus a value is
easy to parse in JS (`id.startsWith("quality:")`, `id.slice(8)`), and easy to read in a
log. The full id list is in `docs/08-design.md`.

`format_menu` is built with `&[&formats[0], …]` because the array is fixed. `quality`,
`display` and `corner` are built in loops because their length depends on data.

### `show_menu` (lines 454–462)

```rust
fn show_menu(window: tauri::Window, state: MenuState) -> Result<(), String> {
    let menu = build_menu(&window, &state)?;
    window.popup_menu(&menu)
}
```

The menu is a local value. It lives until the popup closes. Nothing is stored, so the next
open rebuilds from fresh state.

### `on_menu_event` (lines 527–536)

```rust
.on_menu_event(|app, event| {
    let id = event.id.0.clone();
    if id == "quit" {
        app.exit(0);
        return;
    }
    let _ = app.emit("menu-action", id);
})
```

- **`event.id.0`** — Tauri's `MenuId` is a tuple struct around a `String`; `.0` is the
  raw id.
- **`quit` and `about` are the Rust-only actions.** `quit` exits; `about` shows a native
  message dialog with the crate version (`env!("CARGO_PKG_VERSION")`) using the dialog
  plugin's Rust API. Everything else needs the page's settings or list, so Rust forwards
  the id as `menu-action` and the page handles it.
- **`let _ =`** — a failed emit (window already closing) is not worth crashing over.

## Window placement

### `place_on_monitor` (lines 464–509)

```rust
let target = &monitors[monitor.min(count - 1)];
```

Clamping, not indexing: a saved `display: 5` from a three-monitor setup cannot panic. It
falls back to the last monitor; the page then resets its saved index to 0.

```rust
let scale = target.scale_factor();
let margin = (SCREEN_MARGIN * scale).round() as i32;
```

`SCREEN_MARGIN` is 16 **logical** pixels. The position API wants physical pixels, so the
margin is multiplied by the monitor's scale factor. At 150% the gap is 24 physical pixels,
which looks like 16 to the user.

```rust
let area = target.work_area();
```

The work area excludes the Windows taskbar and Linux panels that reserve space. Using the
full monitor rect is the classic bug where a bottom-right window hides under the taskbar;
audit finding P2 was exactly that.

```rust
let left = area.position.x + margin;
let top = area.position.y + margin;
let right = area.position.x + screen.width as i32 - size.width as i32 - margin;
let bottom = area.position.y + screen.height as i32 - size.height as i32 - margin;
```

`area.position` is not always `0,0`: a second monitor can start at `1920,0`, and one to
the left can start at `-1366,149`. Every edge is relative to the area's origin.

The `match corner` maps the four strings; the `_` arm is bottom-right, which is also the
startup default.

`set_position(PhysicalPosition::new(x, y))` moves the window immediately. The function
returns the monitor count so the page can update its Display submenu.

### `place_window` (lines 511–519)

A thin command wrapper. The page calls it with `{ monitor, corner }`; Tauri maps those to
the arguments.

## `run` (lines 521–557)

```rust
.plugin(tauri_plugin_dialog::init())
.plugin(tauri_plugin_clipboard_manager::init())
.manage(lan::LanState::default())
```

- **dialog** — native file/folder pickers.
- **clipboard** — `copy_text`.
- **`manage`** — creates the one `LanState` the phone commands share.

```rust
.setup(|app| {
    if let Some(window) = app.get_webview_window("main") {
        let _ = place_on_monitor(&window, 0, "bottom-right");
        let _ = window.show();
    }
    Ok(())
})
```

The window starts hidden (config), is placed while hidden, then shown. Placing after show
would flash at the wrong spot for one frame.

```rust
.invoke_handler(tauri::generate_handler![
    default_output_root, convert, reveal, open_folder, copy_text,
    place_window, show_menu, lan::lan_start, lan::lan_stop
])
```

`generate_handler!` is the allow-list. A command not listed here cannot be called from the
page, even if it is `pub`.

`.expect("failed to run Drop Station")` is the last line: if the event loop cannot start,
there is nothing useful to recover.

## Lines worth pausing on

- **`report.files.into_iter()` after reading aggregates** — order matters because the
  field is moved.
- **`monitor.min(count - 1)`** — the only thing standing between a saved index and a
  panic.
- **`work_area()` vs `bounds()`** — the taskbar.
- **`scale_factor()` on the target monitor** — mixed-DPI setups have different factors per
  display.
- **`event.id.0`** — Tauri's menu id is a newtype, not a `String`.
- **`None::<&str>`** — a generic `None` needs its type spelled out.
