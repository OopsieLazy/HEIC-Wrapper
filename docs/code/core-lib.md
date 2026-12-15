# `core/src/lib.rs` — the front door

Line numbers are from the Phase 1 snapshot. Function and type names are the stable index;
if a line moves, look for the name, not the number.

## What this file is

The library's public face. Everything the CLI, the future desktop app, and the future phone
server are allowed to call is declared or re-exported here. If a function is not reachable
from this file, it is an implementation detail and can change freely.

## Line by line

**`#![forbid(unsafe_code)]`** — the strongest crate-level promise Rust offers short of a
separate audit. No module in `core` can use `unsafe`, even if a dependency does. For a tool
that parses hostile phone photos, that removes a whole class of memory bugs from our code.

**Module declarations (`mod decode; …`)** — private modules. They hold the real work but
are not part of the public API.

**`pub mod options; pub mod paths; pub mod report; pub mod scan;`** — public modules for
types callers need to name, such as `ConvertOptions` and `OutputFormat`.

**Re-exports (`pub use …`)** — a short import surface. A caller writes
`use heic_drop_core::convert_batch`, not the internal module path. This also lets us move a
function between modules later without breaking callers.

**`CoreError` variants** — one variant per thing that can go wrong at the batch level:

| Variant | Meaning | Why it carries a path |
| --- | --- | --- |
| `Read` / `Write` | OS refused an operation | the UI can name the file |
| `TooLarge` | size cap hit | shows actual size and the limit |
| `NotHeic` | bytes are not a HEIC/HEIF container | distinguishes "wrong file" from "corrupt" |
| `Decode` | decoder rejected the file | message is kept short for the UI |
| `Encode` | encoder failed | usually our bug, not the user's |
| `NoDesktop` | no Desktop folder found | tells the user to pass `--out` |
| `UnsafePath` | a target escaped the batch folder | a security event, not a normal error |

**`pub type Result<T> = std::result::Result<T, CoreError>;`** — every fallible function in
the crate returns this alias, so signatures stay readable.

## Why the error enum is not `anyhow`

`anyhow` is convenient at an application boundary but erases the type. The core needs to
distinguish "this file is too large" from "this file is corrupt" so the UI can show the
right message and the tests can assert the right branch. `thiserror` gives typed errors
with `Display` for logs.

## What is deliberately missing

No global state, no logging framework, no configuration file reader. Phase 1 is a pure
function: paths in, report out. That is what makes it testable and what will let the phone
server call it without starting a second copy of the app.
