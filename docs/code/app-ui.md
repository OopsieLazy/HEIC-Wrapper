# `app/` — the page: HTML, CSS and `main.js`

## What these files are

The webview half of the desktop app. `core/` converts; Rust exposes commands; these three
files draw the 300 × 210 window, collect paths, call the commands, and show the result.

There is no framework and no build-time UI library. Vite bundles the ES module and the CSS
and nothing else. The whole page state is one plain object.

| File | Job |
| --- | --- |
| `index.html` | static structure: title bar, body, footer, drop overlay, phone sheet |
| `src/main.js` | state, menu actions, list rendering, conversion, phone logic |
| `src/styles.css` | the widget look: hard colours, radii, states |

## `index.html`

The shell is deliberately small:

```
#app
├─ header.titlebar      ⋮  Drop Station  …  –  ×
├─ main.body
│  ├─ #prompt           empty state: "Drop HEIC / or right-click for options"
│  └─ #results          status line, list, batch footer
├─ footer.bar           meta label, Phone, Convert
├─ #dropOverlay         full-window drop hint
├─ #phoneSheet          QR, URL, Copy link, Stop
└─ #toast               transient message
```

Details that matter:

- **`data-tauri-drag-region`** on the brand and the spacer lets the user drag the
  borderless window. It is on a `<span>`, not the whole header, so the buttons still work.
- **`#menuBtn` (`⋮`)** and **`#metaBtn`** both call the same `openMenu()`.
- **`#prompt` and `#results` are siblings.** Exactly one is visible. The JS toggles the
  `hidden` class; no layout is rebuilt.
- **`#dropOverlay`** sits above everything while a drag is over the window.
- **`#phoneSheet`** covers the body but not the title bar, so the window can still be
  moved or closed while the sheet is open.
- **`aria-live="polite"`** on the results section and **`role="status"`** on the toast and
  sheet give screen readers the updates without stealing focus.

## `main.js` — setup

### `isTauri`

```js
const isTauri = "__TAURI_INTERNALS__" in window;
```

The same page runs at `localhost:1420` in a normal browser during development. Tauri
injects `__TAURI_INTERNALS__` only inside the desktop webview. When it is absent, the
buttons show "Run inside the desktop app" instead of throwing on `invoke`.

### `KEYS` and `state`

`KEYS` is the localStorage namespace: `dropstation.format`, `.quality`, `.screen`,
`.corner`, `.saveRoot`, `.overwrite`, `.openOnDone`, `.phoneAuto`.

`state` is the single source of truth:

```js
const state = {
  inputs: [], format: "jpeg", quality: 95, outputRoot: "", batchDir: "",
  running: false, screen: 0, screens: 1, corner: "bottom-right",
  overwrite: false, openOnDone: false, phoneAuto: true, phoneOn: false,
  phoneInfo: null, lastReport: null, menuOpen: false, pendingPhone: false,
};
```

Why one object: the native menu needs a snapshot (`menuState()`), the list needs the
inputs, and the conversion needs the options. Splitting them into many variables would
mean keeping parallel copies in sync.

`phone` holds only a timer id, so it is separate: it is not a setting, just a handle.

### `el`

One lookup table for every element. `getElementById` runs once at load. The rest of the
file uses `el.convertBtn`, not repeated DOM queries.

## Helpers

| Function | Why it exists |
| --- | --- |
| `baseName(path)` | splits on `/` and `\`, returns the last non-empty part |
| `mb(bytes)` | `0`, `12 K`, `4.0 M`; short enough for a 300 px row |
| `seconds(ms)` | `850 ms` or `25.8 s` |
| `itemWord(n)` | "1 item" vs "2 items" |
| `displayPath(path)` | `…\HEIC Converted\2026-12-12_1058` for the footer |
| `cornerLabel(corner)` | `bottom-right` → `Bottom right` for a toast |
| `toast(text, isError)` | shows for 2.4 s, then hides; one timer, so a new toast resets it |

`displayPath` keeps the last two components because the full path does not fit. The
`title` attribute on the footer carries the full path for a hover.

## Settings

`load(key, fallback)` catches a blocked `localStorage` and returns the fallback. `save`
swallows the same error: losing a remembered choice is not worth a crash.

`loadSettings()` validates every value:

- format must be one of `FORMATS`; otherwise `jpeg`;
- quality is rounded and clamped to 60–100;
- screen must be a non-negative integer;
- corner must be one of `CORNERS`;
- the three booleans are read as `"1"`/`"0"`.

Why validate: localStorage is editable by the user and survives version changes. A bad
value should fall back, not break the menu.

## The native menu

### `menuState()`

Returns exactly the shape `MenuState` in Rust expects: camelCase keys, `saveDefault` as a
boolean, `saveLabel` as `null` or a shortened path.

### `openMenu()`

```js
async function openMenu() {
  if (!isTauri || state.menuOpen) return;
  state.menuOpen = true;
  try {
    await invoke("show_menu", { state: menuState() });
  } catch (error) {
    toast(String(error), true);
  } finally {
    state.menuOpen = false;
  }
}
```

`state.menuOpen` stops a double-click or a right-click plus `⋮` from opening two native
popups. The flag resets in `finally`, so an error cannot leave it stuck. `invoke` resolves
when the popup closes, not when it opens.

### `handleMenu(id)`

One dispatch function for every `menu-action` event:

```js
if (id === "phone")  return void togglePhone();
if (id === "files")  return void pickFiles();
…
if (id.startsWith("format:"))  return setFormat(id.slice(7));
if (id.startsWith("quality:")) return setQuality(id.slice(8));
if (id.startsWith("display:")) return void chooseDisplay(Number(id.slice(8)));
if (id.startsWith("corner:"))  return void chooseCorner(id.slice(7));
```

The prefix lengths match the ids in `docs/08-design.md` (`"quality:"` is 8 characters).
`return void fn()` makes it explicit that the dispatcher returns nothing while starting an
async action. The toast in each setter is the feedback: the menu is already closed by the
time the action runs.

## Inputs and the list

### `addInputs(paths)`

1. Keeps only non-empty strings.
2. Deduplicates against `state.inputs` and within the new batch (`Set`).
3. Calls `resetResults()` — adding files after a run must not leave an old report attached
   to a new set.
4. Updates the button/meta and draws the preview.

The preview is only a count and the first six names. The full list exists after a run,
when there are statuses and actions to show.

### `resetResults()`

Clears `lastReport`, `batchDir`, the summary, the batch footer and the list. It is the
single place that decides "there is no report yet", so `renderMode()` can rely on
`!state.inputs.length && !state.lastReport`.

## Placement

```js
async function placeWindow() {
  const count = Number(await invoke("place_window", { monitor: state.screen, corner: state.corner })) || 1;
  state.screens = count;
  if (state.screen >= count) {
    state.screen = 0;
    save(KEYS.screen, 0);
    await invoke("place_window", { monitor: 0, corner: state.corner });
  }
}
```

- Rust returns how many monitors exist. That count is what the Display submenu uses.
- If the saved display is gone, reset to 0 and move again. Rust also clamps, but the page
  must fix its saved value or every later menu would show the wrong check mark.
- `await` matters at startup: the window was placed bottom-right in Rust before `show`;
  this call re-applies the user's remembered display and corner.

`chooseDisplay` rejects a missing index and an out-of-range one before saving.
`chooseCorner` validates against `CORNERS`.

## Conversion

```js
const report = await invoke("convert", {
  request: {
    inputs: state.inputs,
    outRoot: state.outputRoot || null,
    format: state.format,
    quality: state.quality,
    overwrite: state.overwrite,
  },
});
```

The page sends a plain object. Tauri maps it to `ConvertRequest`; the camelCase attribute
in Rust maps `outRoot` to `out_root`.

While it runs:

- `state.running` blocks a second convert, Clear, and the pickers.
- `#results` replaces `#prompt`.
- `onProgress` receives `{ done, total, name, source, status }` and appends a live row.
- The summary shows `done/total`.

After it runs:

- `renderReport` replaces the live rows with final rows.
- Each row has `OK` / `SKIP` / `ERR`, a name, a size or error message, and `S` / `C`
  buttons.
- `wireRowDrag(row, file, onClick)` makes `OK` and `SKIP` rows draggable. A left-button
  pointer press records the start point; moving at least `DRAG_THRESHOLD` (6 px) starts
  `invoke("start_drag", { paths: [file.target] })` and suppresses the following click.
  Releasing before the threshold leaves the normal click-to-reveal behaviour. Error rows
  return early and have no drag.
- The batch footer shows the shortened path and enables `Open`.
- `state.running` and the button label reset in `finally`, so an error cannot leave the UI
  stuck on "Working".

`renderReport` reads `report.files` first, then the aggregates. The Rust DTO was built the
same way, so the page and the core agree on counts.

Row actions use `textContent` for names and messages, and `title` for the full text. A
file named `<img onerror=…>` is displayed literally, not parsed as HTML.

## Phone

### Start

`startPhone()`:

1. If the server is already on, just show the sheet.
2. Put "Starting…" in the sheet and clear the QR box.
3. `invoke("lan_start")` returns `{ url, address, port, qrSvg }`.
4. Put `info.qrSvg` into the QR box with `innerHTML` — this is the one place HTML is
   inserted, and the string comes from the Rust QR renderer, not from user input.
5. Set the URL text, turn the Phone button green (`.on`).
6. Set the hint: if `info.address` differs from `info.url`, show
   `Same Wi-Fi. If nottco.local fails, use <address>`; otherwise the plain "scan or type"
   line. The IP fallback matters on phones that cannot resolve `.local`.

On failure the sheet stays open and shows the error, so the user is not left with a silent
button.

### Stop

`invoke("lan_stop")`, clear the QR/URL, remove `.on`, hide the sheet, toast. The server
closes its listener; the old URL stops responding.

Closing the sheet with `×` only hides it. The Phone button stays green and reopens the
same URL, which is what the design record promises.

### Auto-convert debounce

One upload event arrives per photo. Converting after each one would create one timestamped
folder per photo.

```js
function schedulePhoneConvert() {
  if (!state.phoneAuto || !state.pendingPhone || state.running) return;
  clearTimeout(phone.timer);
  phone.timer = setTimeout(() => {
    phone.timer = 0;
    if (state.running || !state.pendingPhone) return;
    state.pendingPhone = false;
    void convert();
  }, 500);
}
```

- `pendingPhone` is set by `onPhoneUpload`.
- Each new upload clears the previous timer and starts a new 500 ms wait.
- When the phone goes quiet, `convert()` runs once for the whole set.
- If a conversion is already running, the timer returns and `finally` in `convert` calls
  `schedulePhoneConvert()` again. That is the second chance for uploads that arrived
  during a run.
- `phone.timer = 0` makes a later `clearTimeout(0)` harmless.

## Wiring and boot

`wireUi()` attaches every listener once:

- Convert, Open, sheet Close, Copy link, Stop, Phone.
- `⋮`, meta label, and `contextmenu` on the title bar all open the menu.
- Keyboard: `F` files, `D` folder, `C` convert, `P` phone, `Esc` closes the sheet or
  clears the list. Modifier keys are ignored so browser/app shortcuts still work.

`boot()`:

1. Load settings and wire the UI.
2. Show the empty prompt.
3. In a plain browser, stop here.
4. In Tauri: attach minimize/close, place the window.
5. Listen for `convert-progress`, `menu-action` and `phone-upload`.
6. Listen for Tauri drag-drop: `over` shows the overlay, `drop` hides it and adds paths,
   anything else hides it.

Each `listen` has its own `try`/`catch`. A missing event name should log one warning, not
stop the rest of the boot.

## `styles.css`

### Tokens

`--bg`, `--panel`, `--hover`, `--fg`, `--dim`, `--line`, `--line-bright`, `--sel`, `--ok`,
`--err`, `--warn`. One accent is used for meaning: amber = primary or selected.

There is no gradient token, no shadow token, no blur. The window is opaque.

### Radii by role

| Element | Radius |
| --- | --- |
| Window | 16 px |
| Drop target / result panel | 12 px |
| Buttons (`pill`) | 8 px |
| Small buttons / menu button | 6 px |
| List rows | 5 px |

The design record explains why: one radius on everything is an AI-default tell.

### Layout

`#app` is `position: fixed; inset: 0; display: flex; flex-direction: column`. The title
bar is 28 px, the footer 38 px, the body takes the rest. The list scrolls inside the body;
the window never grows.

The 300 × 210 size is enforced twice: `tauri.conf.json` and the fixed window. CSS does not
set a width, so the page simply fills whatever the window gives it.

### States

- `.hidden { display: none !important; }` — one switch for prompt/results/footer/sheet.
- `.row.skipped .tag` is amber, `.row.error .tag` red, default green. `.row.draggable`
  shows a grab cursor; action buttons keep the pointer cursor.
- `.pill:disabled` drops opacity and removes the amber fill.
- `:focus-visible` is a 1 px amber outline inset by 1 px, so it is visible on the dark
  panel without shifting layout.
- `@media (prefers-reduced-motion: reduce)` turns off the toast transition.

## Lines worth pausing on

- **`"__TAURI_INTERNALS__" in window`** — the cheapest runtime check for the desktop
  shell.
- **`state.menuOpen`** — a native popup is modal; guard against two.
- **`resetResults()` on add** — otherwise a new batch shows the old report.
- **`state.screen >= count`** — a monitor can be unplugged between runs.
- **`report.files` before aggregates** — a moved field cannot be read afterwards.
- **`innerHTML` only for `info.qrSvg`** — everything user-derived uses `textContent`.
- **`clearTimeout` + 500 ms** — turns N upload events into one conversion.
- **`finally` in `convert`** — the UI always leaves the "Working" state.
