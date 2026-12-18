# 08 — Design: the small Drop Station widget

Status: the shell was rebuilt 2026-12-12 as a **300 × 210** widget with a native
title-bar menu. The LAN phone upload is built and tested on Windows. Native drag-out is
built 2026-12-17 (ADR-0012) and verified on Windows (Desktop + Explorer folder); a real
Linux drop, Linux packaging, and high-DPI remain open.

## The direction in one sentence

A **300 × 210** floating panel with 16 px rounded corners, one flat amber accent on
black, a native context menu for every setting, and a drop target that becomes the result
list. No gradients, no glow, no terminal decoration.

The first pass was a 1990s DOS menu. The second was a 300 × 400 widget with seven rows.
The owner reviewed that and asked for the rows to move into a right-click menu on the
title bar so the window could get much smaller. This is that third pass: the *window* is
mostly drop target and results, while the *menu* carries the settings.

## What the AI-default look does, and what this app does instead

The 2026 writing on AI design agrees on the cluster: indigo-to-violet gradients, gradient
text, identical rounded cards, one soft shadow, glass and glow, centered heroes, emoji
icons, decorative badges, filler copy, and motion with nothing to say. Any one is fine in
the right hands. Several together mean nobody chose.

| AI default | Drop Station |
| --- | --- |
| Purple/indigo gradient, gradient text | No gradients anywhere. One flat amber `#ffb000`. |
| Same large radius and shadow on everything | 16 px window, 12 px panels, 8 px buttons, 5–6 px chips. No soft shadow. |
| Glassmorphism, neon glow, frosted panels | None. Opaque near-black `#0a0a0b`, no blur, no glow. |
| Centered hero, three identical cards | A drop target and a result list. The only centered thing is the empty-state prompt, because that is the click/drop target. |
| Emoji or a default icon set | Text only: `⋮`, `–`, `×`, `OK`/`SKIP`/`ERR`, `S`/`C`, `Open`. |
| Decorative badges and dots | Colour carries status only: amber action, green OK/phone-on, red error, amber skip. |
| Filler copy ("seamless", "supercharge") | Concrete: `JPEG · 95 · 4`, real filenames, real paths, file sizes, elapsed time. |
| Motion with nothing to say | A 120 ms toast fade. Reduced-motion turns it off. |
| Uniform section rhythm | Title bar, drop/list area, footer, and phone sheet each have a different job and height. |

### Deliberate exceptions

- **Near-black, not a tinted "premium dark" surface.** The owner asked for colour over
  black. `#0a0a0b` is a hard surface, not a purple wash.
- **One accent used for meaning.** Amber means primary or selected, never decoration.
- **Rounded corners.** Requested, and correct for the widget genre. Radii differ by role.
- **A system sans, not a display font.** The window is a native file utility; Segoe UI
  Variable keeps it legible at 300 px.
- **A native menu, not a DOM menu.** A webview cannot paint outside its 300 px rectangle,
  so a submenu in HTML would be clipped. A native popup can extend over the desktop.

## The window

| Property | Value |
| --- | --- |
| Client size | 300 × 210 logical px, fixed |
| Frame | Borderless, transparent, no native shadow |
| Corners | 16 px panel radius, drawn by the webview |
| Title bar | 28 px strip; `⋮` menu, brand, free drag area, `–`, `×` |
| Body | Flexible drop target or result list |
| Footer | 38 px: meta label, `Phone`, `Convert` |
| Placement | Any corner of any connected display, 16 px from the work-area edges |
| Theme | Black only; no light mode |

`transparent` plus CSS `border-radius` gives the rounded silhouette on Windows and under
a Linux compositor. On a Linux session without compositing the corners may paint black;
that is recorded as an open item, not hidden.

### Why the window got smaller

The old seven-row menu took roughly 160 px of vertical space. Moving Format, Quality,
Save to, Display, Corner, and Settings into a native popup leaves the window with one
job: show the drop target and the result list. The window lost 190 px of height and the
menu gained room to grow without affecting the window.

### Opening on a specific monitor and corner

- Rust places the window in the **bottom-right of display 1** at startup.
- The title-bar menu's **Display** submenu lists each connected display.
- **Corner** offers Bottom right, Bottom left, Top right, Top left.
- Changing either saves the choice in `localStorage` (`dropstation.screen`,
  `dropstation.corner`) and moves the window immediately.
- An unplugged display cannot strand the window: Rust clamps an out-of-range index to the
  first display, and the page resets the saved index after placement.
- Position math uses the monitor's **work area** (not the full rectangle) and its scale
  factor, with a 16 logical-pixel margin. That keeps the panel above the Windows taskbar
  and above Linux panels that reserve space.

The code is `place_on_monitor` in `app/src-tauri/src/lib.rs`; the page calls
`invoke("place_window", { monitor, corner })`.

## The native title-bar menu

Right-click the title bar, click `⋮`, or click the footer meta label. The menu is rebuilt
on every open from the page's current settings, so check marks are always true.

```
Phone upload: off            toggle the LAN server
────────────
Add photos…
Add folder…
────────────
Format ▸          JPEG ✓ / WebP / PNG
Quality (JPEG) ▸  100 / 95 ✓ / 90 / 85 / 80
────────────
Display ▸         Display 1 ✓ / Display 2 / Display 3
Corner ▸          Bottom right ✓ / Bottom left / Top right / Top left
Save to ▸         Desktop / HEIC Converted ✓ / Choose folder… / Current: …\Photos
Settings ▸        Overwrite existing files
                  Open folder when done
                  Convert phone sends automatically ✓
────────────
Convert now
Clear list
About Drop Station 0.1.0
────────────
Quit Drop Station
```

- Check marks show the current format, quality, display, corner, save mode and settings.
- `Convert now` is disabled when the list is empty or a conversion is running.
- `Clear list` is disabled when the list is empty.
- `Quit` is handled in Rust (`app.exit(0)`); every other id is emitted to the page as
  `menu-action`.
- The menu is built by `build_menu` in `app/src-tauri/src/lib.rs`. Item ids are stable:
  `phone`, `files`, `folder`, `format:*`, `quality:*`, `display:*`, `corner:*`,
  `save:*`, `settings:*`, `convert`, `clear`, `about`, `quit`. `about` and `quit` are
  handled in Rust; `about` opens a native message dialog with the crate version.
- Format, quality, display, corner, save root and the three settings persist in
  `localStorage` under `dropstation.*`.

### Why a native popup instead of HTML

Submenus must be able to extend past the window. A DOM menu is clipped by the webview at
300 px, and any popup that fits inside the window would either cover the drop target or
force the window bigger again. A native menu is also keyboard-accessible and matches the
OS look. The trade-off is that the menu is built in Rust, so the page sends its state on
every open.

## The drop target and results

Empty state:

```
Drop HEIC
or right-click for options
```

- The whole middle is a drop zone; files and folders are accepted.
- A drag shows a full-window amber outline with "Drop HEIC".

After files are added, the same area becomes the list:

```
Ready                        4 items
IMG_3136.HEIC
IMG_3137.HEIC
IMG_3138.HEIC  +1
```

During conversion, live rows appear as each file finishes. The final report replaces them:

```
Done                    2 ok · 0 skip · 0 fail · 25.8 s
OK    IMG_3136.jpg                     4.0 M  S C
OK    IMG_3137.jpg                     4.0 M  S C
…\HEIC Converted\2026-12-12_1058       Open
```

- `S` reveals the file, `C` copies its path. Clicking a row also reveals it.
- Pointer-dragging an `OK` or `SKIP` row starts a native **copy** drag (6 px threshold);
  drop it on the Desktop or a folder and the batch copy stays in place. Error rows are
  not draggable. `S`, `C`, and `Open` remain the fallbacks if drag is unavailable.
- Error rows keep the decoder message and offer a copy of the source path.
- The footer shows the timestamped batch folder and an `Open` button.
- The list scrolls; the window never grows.

## Phone sheet

The `Phone` button (or the menu item) starts the server (port 80 if free), advertises
`nottco.local`, and opens a full-width sheet over the body:

```
Phone upload                                      ×
┌──────────┐  http://nottco.local/
│ QR code  │  Same Wi-Fi. If nottco.local fails, use
│          │  http://192.168.2.56/
└──────────┘  [Copy link] [Stop]
```

- The QR code is a black-on-white SVG generated in Rust.
- The link is the mDNS name, so there is no IP or port to read when port 80 is free.
- The IP fallback is shown only when it differs from the main link; a phone that cannot
  resolve `.local` still has a route.
- `Copy link` puts the main URL on the clipboard.
- `Stop` closes the listener and withdraws the mDNS name; the URL immediately stops
  responding and the name stops resolving.
- Closing the sheet with `×` leaves the server running; the `Phone` button turns green
  and reopens the sheet.
- The sheet covers the body but not the title bar, so the window can still be moved,
  minimized, or closed.

## Colour, type and shape

| Token | Value | Use |
| --- | --- | --- |
| `--bg` | `#0a0a0b` | Window background |
| `--panel` | `#121215` | Drop target, list, phone card |
| `--fg` | `#ececec` | Body text |
| `--dim` | `#8b8b92` | Paths, hints, secondary values |
| `--line` | `#26262b` | Hairline separators |
| `--line-bright` | `#33333a` | Window border, button borders |
| `--sel` | `#ffb000` | Primary action, focus, QR frame |
| `--ok` | `#4ade80` | Converted, phone on |
| `--err` | `#ff5d5d` | Failed |
| `--warn` | `#fbbf24` | Skipped / already exists |

- Type: Segoe UI Variable Text with a system-sans fallback, 12 px body, 8.5–11 px
  secondary, tabular numerals.
- Shape: 16 px window, 12 px panels, 8 px buttons, 6 px small buttons, 5 px rows.
- No token is a gradient stop. There is no shadow token.

## App icon

`app/src-tauri/app-icon.svg` is the source. It is the **lower half of the green diamond**:
a rounded downward triangle with no lettering and no separate arrow. The triangle is split
into four folded planes with crease lines and light-from-upper-left shading, so it reads as
folded paper; the shape itself is the download mark. It borrows the Git logo's diamond
geometry without copying its colours or branch lines. `npx tauri icon
src-tauri/app-icon.svg` regenerates the ICO, ICNS, PNG and Windows Store sizes.

## Prompt mark

The centre-panel mark above "Drop HEIC" is the same folded half-diamond as the app icon.
It lives in `app/src/assets/mark.svg` with the viewBox cropped to the artwork so it fills
a 24 px-wide slot; `index.html` uses it as an `<img>` with `alt=""` (decorative) and the
old amber square style in `.prompt-mark` is gone. Vite inlines the small SVG into the
built page, so there is no extra runtime request.

The earlier amber rounded square (18 px, radius 6, `--sel`) is kept for reference at
`app/src-tauri/reference/amber-square-icon.svg`, and that file is also the amber app-icon
alternative. The app icon itself remains the green triangle (`app/src-tauri/app-icon.svg`,
with the taskbar scale note above).

**Taskbar legibility (2026-12-14).** The original art spans 960 of the 1024 canvas
width, so at 32 px it filled the width and left the height mostly empty. The fix is one
uniform scale of 1.05 about the canvas centre, which brings the drawing to the full
canvas width and leaves its proportions exactly as drawn. Nothing is stretched, and the
background stays transparent.

Two other attempts were rejected and are not in the file: a non-uniform stretch (made
the folds look thin) and a dark rounded tile behind the triangle. The shape is two-to-one,
so it can never fill a square slot completely without distortion.
## Research

Sources read for the first design pass (2026-12-11):

- Codex Design, "AI UI Design Tells", 2026-11-05.
  <https://codexdesign.io/guides/ai-ui-design-tells>
- IOV Labs, "The Tells: A Measurable Taxonomy of the AI-Generated Design Look",
  2026-06-02. <https://labs.iovstudio.kr/en/papers/ai-design-tells>
- Dev Community, "The Purple Gradient Problem", 2026-09-13.
  <https://dev.to/james_anderson_h/the-purple-gradient-problem-why-ai-ui-all-looks-alike-and-how-to-fix-it-3j65>
- Undefault, "The AI look: a catalogue of tells".
  <https://undefaultstudio.com/tells>
- Paralect, "Signs of AI slop in design".
  <https://www.paralect.com/blog/signs-of-ai-slop-in-design>
- Design Lounge, "AI slop, measured".
  <https://www.designlounge.live/review>

The common finding: a model answers with the most probable continuation, and for UI the
most probable continuation is the average of published interfaces. The fix is not a
longer ban list; it is a named art direction, real constraints, and content specific to
the product.

## Open items

- **Linux drag-out drop test**: the native gesture is built (ADR-0012) and verified on
  Windows (Desktop + Explorer folder), but a real Linux X11/Wayland drop still needs to be
  observed before Phase 2 is marked done. The list still ships the `S` / `C` / `Open`
  fallbacks.
- **Verify on Linux**: rounded transparent corners need a compositor; the native popup,
  listener bind, drag-out, and conversion are unverified there.
- **High-DPI check** at 125% and 150% Windows scaling, especially the monitor-placement
  math and the smaller window.
- **iOS picker may transcode.** Safari can hand the page a JPEG even when the user picks a
  HEIC. The server only accepts HEIC, so this needs a real-iPhone test and, if it happens,
  either JPEG support or a note in the phone page.
- **Idle auto-stop is in place.** Ten minutes without a request closes the listener and
  withdraws the mDNS name. Temp upload folders from the session are removed on a clean
  exit, and crash leftovers are swept after 24 hours.
- **Firewall prompt**: the first `Phone` click opens a socket on `0.0.0.0`, so Windows
  may ask once. On Windows the phone sheet now includes "If the phone cannot connect, allow Drop Station in Windows Firewall." There is no automatic detection or rule edit.
- **CSP**: the desktop page uses a strict CSP in `tauri.conf.json`, and the phone server
  adds a CSP plus `nosniff`, `no-referrer` and `no-store` headers on every response
  (2026-12-14).
