# 08 — Design: the small Drop Station widget

Status: Phase 2 shell built 2026-12-12. Native drag-out is still open (ADR-0009).
Verified on Windows: the 300 × 400 rounded panel, cycling across three displays, and a
1-file PNG conversion through the window (34.9 s in a debug build). Linux and high-DPI
are still unverified.

## The direction in one sentence

A **300 × 400** floating panel with 16 px rounded corners, one flat amber accent on
black, compact 25–26 px rows, small controls, and no terminal decoration.

The first pass was a 1990s DOS menu: monospace, all caps, hairline rules, a `>` cursor.
The owner reviewed it and asked for rounder edges, a less terminal feel, a much smaller
window like an iPhone widget popup, and small buttons. This document reflects that
second direction. The research below still applies: the fix for generic AI design is a
specific direction, not a longer ban list.

## What the AI-default look does, and what this app does instead

The 2026 writing on AI design tells agrees on the cluster: indigo-to-violet gradients,
gradient text, identical rounded cards, one soft shadow, glass and glow, centered
heroes, emoji icons, decorative badges, filler copy, and motion with nothing to say.
Any one is fine in the right hands. Several together mean nobody chose.

| AI default | Drop Station |
| --- | --- |
| Purple/indigo gradient, gradient text | No gradients anywhere. One flat amber `#ffb000`. |
| Same large radius and shadow on everything | One panel radius (16), smaller row radii (8), square-ish pills. No soft shadow. |
| Glassmorphism, neon glow, frosted panels | None. Opaque near-black `#0a0a0b`, no blur, no glow. |
| Centered hero, three identical cards | A left-aligned utility menu and a result list. Nothing is centered. |
| Emoji or a default icon set | Text only: `F`/`D` keycaps, `OK`/`SKIP`/`ERR` tags, `–`/`×` window buttons. |
| Decorative badges and dots | Colour carries status only: amber selected, green OK, red error, blue lossless. |
| Filler copy ("seamless", "supercharge") | Concrete: item counts, real paths, per-file sizes, elapsed time. |
| Motion with nothing to say | A 100 ms progress fill and a 120 ms toast fade; reduced-motion turns both off. |
| Uniform section rhythm | Title bar, menu rows, results panel and footer each have a different job and height. |

### Deliberate exceptions

- **Near-black, not a tinted "premium dark" surface.** The owner asked for colour over
  black. `#0a0a0b` is a hard surface, not a purple wash.
- **One accent used for meaning.** Amber means selected or primary, never decoration.
- **Rounded corners.** Requested, and correct for the widget genre. Radii differ by
  role instead of one radius on everything.
- **A system sans, not a display font.** The window is a native file utility; Segoe UI
  Variable keeps it legible at 300 px. It is not the default Inter-with-purple-page.

The test that matters: could this screen belong to almost any other product? The six
menu rows, the amber cursor-free selection, the screen picker and the per-file log are
specific to a batch converter.

## The window

| Property | Value |
| --- | --- |
| Client size | 300 × 400 logical px, fixed |
| Frame | Borderless, transparent, no native shadow |
| Corners | 16 px panel radius, drawn by the webview |
| Title bar | 30 px strip; the brand block and the free space are drag regions |
| Controls | `–` minimizes, `×` closes, through the Tauri window API |
| Placement | Bottom-right of a chosen display, 16 px from both edges |
| Theme | Black only; no light mode |

`transparent` plus CSS `border-radius` gives the rounded silhouette on Windows and under
a Linux compositor. On a Linux session without compositing the corners may paint black;
that is recorded as an open item, not hidden.

### Opening on a specific monitor

The `Screen` row answers "open it in the corner of a specific monitor".

- At startup Rust places the window in the **bottom-right** corner of display 1.
- Click the row, press `←`/`→` on it, or press `M` to cycle displays. The window jumps
  to the bottom-right of the next display immediately.
- The choice is saved in `localStorage` under `dropstation.screen` and re-applied on the
  next launch.
- The Rust command clamps an out-of-range index to the first display, so unplugging a
  screen cannot put the window off-screen.
- Position math uses the monitor's **work area** (not the full rectangle) and its scale
  factor, with a 16 logical-pixel margin. That keeps the panel above the Windows
  taskbar and above Linux panels that reserve space.

The code is `place_on_monitor` in `app/src-tauri/src/lib.rs`; the page calls
`invoke("place_window", { monitor, corner: "bottom-right" })`.

## The menu

Seven compact rows, one selected at a time:

```
Photos                      F
Folder                      D
Format            JPEG WEBP PNG
Quality      [=====o====]   95
Save to      …\Desktop\HEIC Converted
Screen                 Display 1
Convert                  0 items
```

- The selected row is a solid amber bar with black text. There is no `>` cursor.
- `↑` / `↓` move, `Home` / `End` jump, `Enter` runs.
- `←` / `→` change the focused value: format cycles, quality moves by 1, screen cycles.
- `Shift` + `←` / `→` moves quality by 5.
- Single keys: `F` files, `D` folder, `C` convert, `O` output, `M` screen,
  `1`/`2`/`3` format, `[` / `]` quality.
- `Esc` clears the selection and the log.
- The quality control is a native range input, styled with `accent-color`; no gradient
  track is painted in CSS.
- WebP and PNG are lossless in this build, so the quality row shows `Lossless` instead of
  a slider. The value is not silently ignored.
- The Save-to row shortens the home prefix to the last two path segments. The full path
  stays in the row's tooltip.

## The results panel

```
Ready                        4 ok · 0 skip · 0 fail · 1.4 s
OK    IMG_3136.JPG                     5.8 M  S C
OK    IMG_3137.JPG                     5.8 M  S C
SKIP  IMG_3138.JPG                     exists S C
ERR   IMG_3139.HEIC   decoder rejected this file   C
…\Desktop\HEIC Converted\2026-12-11_0727         Open
```

- One row per file, in scan order.
- Live rows appear as each file finishes; the final report replaces them with sizes and
  actions.
- `S` reveals the file, `C` copies its path. Clicking the row also reveals it.
- Error rows keep the decoder message and offer a copy of the source path.
- The footer shows the timestamped batch folder and an `Open` button.
- The list scrolls; the window never grows.

## Colour, type and shape

| Token | Value | Use |
| --- | --- | --- |
| `--bg` | `#0a0a0b` | Panel background |
| `--panel` | `#121215` | Results panel |
| `--fg` | `#ececec` | Body text |
| `--dim` | `#8b8b92` | Paths, keys, secondary values |
| `--line` | `#26262b` | Hairline separators |
| `--sel` | `#ffb000` | Selected row, primary action, slider fill |
| `--ok` | `#4ade80` | Converted |
| `--err` | `#ff5d5d` | Failed |
| `--warn` | `#fbbf24` | Skipped / already exists |
| `--info` | `#60a5fa` | Lossless notice |

- Type: Segoe UI Variable Text with a system-sans fallback, 12 px body, 9–10.5 px
  secondary, tabular numerals.
- Shape: 16 px panel, 12 px results panel, 8 px rows, 9 px primary button, 5–7 px
  pills and keycaps.
- No token is a gradient stop. There is no shadow token.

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
the product. A tell is a cluster, not a single choice. That is why this document starts
with a direction instead of a list of forbidden colours.

## Open items

- **Drag a result row to the Desktop or a folder** (copy, not move). Required by ADR-0009
  before Phase 2 is done. The list currently ships the `S` / `C` / `Open` fallbacks.
- **Verify on Linux**: rounded transparent corners need a compositor; the tray/window
  behaviour is unverified.
- **High-DPI check** at 125% and 150% Windows scaling, especially the monitor-placement
  math.
- **Verify a conversion through the window on Linux**; Windows is verified with a
  1-file PNG batch (28.5 MB output, 34.9 s in a debug build).
- **CSP**: `security.csp` is still `null` because the page is local. Set a strict policy
  before packaging (Phase 5).
