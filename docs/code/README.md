# Code explanations

The owner asked for every change explained "as if I'm a newbie, preferably line by
line." Source comments should explain **why**; this folder explains **what**, in order.

## Convention

One file per source module, named after it:

```
docs/code/core-decode.md
docs/code/core-encode.md
docs/code/core-paths.md
docs/code/app-server.md
```

Each entry:

```
### src/decode.rs
Line 12  `pub fn decode(...)` — the entry point. Takes raw bytes so the desktop drop
         and the phone upload share one path.
Line 18  `.with_max_pixels(100_000_000)` — refuses a 10-gigapixel "image" before it can
         allocate memory. Phone uploads are untrusted.
```

## Rules

- Explain the line's purpose and the reason for it, not a restatement of syntax.
- Call out anything surprising (a cast, a platform check, a retry).
- When a whole block is boilerplate (imports, derives), say so in one line instead of
  padding.
- Keep it in sync with the code in the same pass. Stale explanations are worse than
  none.

## Index

Nothing yet. Phase 1 adds `core-*.md` as the modules land.
