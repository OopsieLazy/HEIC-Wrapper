# 2026-12-14 — path validation and monitor fallback

**Branch:** `fix/0015-path-validation`
**Addresses:** audit M3 (`raw_arg` path validation) and M6 (`place_on_monitor`
comment/code mismatch).

## What changed

`app/src-tauri/src/lib.rs`:

- `check_path_text` rejects empty paths, `"`, and control characters.
- `existing_path` runs that check and confirms the path exists before `reveal` or
  `open_folder` hands it to `explorer` / `xdg-open`.
- `reveal` and `open_folder` use the validated path; Windows still uses `raw_arg` only
  after the character check, so the `/select,"..."` form cannot be broken out of.
- `monitor_index(saved, count)` now implements the documented fallback: an out-of-range
  display index goes to display 1 (index 0), not the last display.
- Three unit tests: bad path text, existing/missing path, monitor fallback.

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`: 3 passed, 0 failed.
- `reveal` is still called with real output paths from the conversion report; validation
  only rejects paths that do not exist or contain unsafe characters.

## Findings

1. **Existing files only:** a skipped or completed file still exists, so the row actions
   keep working. If a user deletes the file between convert and click, the command now
   returns a clear "path not found" error instead of launching Explorer.
2. **`monitor_index` behaviour change:** a saved display 3 that is unplugged now opens
   on display 1 rather than display 2. This matches the comment and the design note.

## Not done

- No canonicalisation; the check is existence plus character safety, enough for the
  only caller (the local webview).
