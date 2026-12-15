# `core/src/options.rs` — the knobs for one batch

## What this file is

Two small types that every entry point shares:

- `OutputFormat` — what file to write.
- `ConvertOptions` — every limit and toggle for a run.

The desktop app fills these from its settings, the CLI from flags, and the phone server
from fixed safe values. One struct means the three entry points cannot drift.

## `OutputFormat`

**`Jpeg | Webp | Png`** — only the formats we actually write. No GIF, no AVIF, no "auto".
A smaller enum is easier to exhaustively match; adding a format becomes a compiler-guided
change.

**`extension()`** — returns `"jpg"`, `"webp"`, or `"png"`. Kept separate from `label()` so
the filesystem name and the UI text can differ (JPEG files usually end in `.jpg`).

**`label()`** — `"JPEG"`, `"WebP"`, `"PNG"` for humans.

**`parse()`** — accepts `jpeg`, `jpg`, `webp`, `png`, case-insensitively. The CLI uses the
`clap` enum instead, but the phone page and a future config file need a tolerant parser.
Unknown input returns `None`, never a default, so a typo cannot silently pick JPEG.

## `ConvertOptions`

| Field | Default | Why |
| --- | --- | --- |
| `format` | JPEG | safest, universally supported |
| `quality` | 95 | high quality without absurd size; JPEG only |
| `overwrite` | false | never replace a file by accident |
| `workers` | cores − 1, capped at 4 | speed without a memory spike |
| `max_file_bytes` | 64 MB | above any real phone photo, below a hostile dump |
| `max_pixels` | 64 MP | covers a 48 MP sensor with headroom |
| `max_memory_bytes` | 512 MB | above a 48 MP RGBA frame (about 192 MB), below a RAM bomb |

**`quality()`** — clamps to `1..=100`. Callers can pass 0 or 255; the encoder would panic
or misbehave. Clamping at the boundary is cheaper than trusting every caller.

**`default_workers()`** — `available_parallelism() - 1`, then clamp to `1..=4`. The minus
one leaves a core for the UI. The cap is the important part: four RGBA frames plus encoder
buffers is roughly the 412 MB peak measured in Phase 1. Using all 16 cores would be a
little faster and much hungrier.

**`is_heic_path()`** — extension check, case-insensitive. Used by the scanner. It is a
cheap filter, not a security check; the decoder still sniffs the actual bytes.

## Tests

- `parses_common_names` — `JPG`, `webp`, `PNG`, and `gif` → `None`.
- `quality_is_clamped` — 0 → 1, 255 → 100.
- `heic_extensions_are_case_insensitive` — `.HEIC` and `.heif` accepted, `.jpg` rejected.

The clamp test originally mutated a `Default` instance and clippy rejected it. It now uses
struct update syntax, which is also clearer about what is being tested.
