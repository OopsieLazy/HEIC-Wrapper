# 2026-12-17 — Phone temp cleanup for every run in the session

**Branch:** `fix/0022-lan-cleanup`
**Addresses:** audit L7 (`docs/audits/2026-12-14-full-build.md`).

## What changed

- `app/src-tauri/src/lan.rs`: `LanState.run_dir: Mutex<Option<PathBuf>>` became
  `run_dirs: Mutex<Vec<PathBuf>>`. `lan_start` appends each successful run folder;
  `cleanup_on_exit` drains the whole list and removes every folder through
  `remove_run_dirs`. Stop → Start no longer overwrites the only remembered folder and
  orphans the previous run until the 24-hour stale sweep.
- Added unit test `exit_cleanup_removes_every_previous_run_folder`: creates two temp run
  folders with files, calls `remove_run_dirs`, asserts both are gone.
- Docs: `docs/code/app-lan.md`, `docs/06-security.md`, `docs/03-implementation.md`,
  `docs/02-roadmap.md`, `docs/08-design.md`, `CHANGELOG.md`.

## Why not delete on Stop?

The conversion list may still reference paths from the uploaded staging folder after the
receiver is stopped (the user can press **Convert** later). Deleting on Stop would be a
data-loss bug; keeping the list and removing all of it on clean exit is safe, while
`clean_stale` still sweeps crash leftovers after 24 hours.

## Verification

- `cargo fmt --all -- --check` (`app/src-tauri`): clean.
- `cargo clippy --all-targets -- -D warnings` (`app/src-tauri`): clean.
- `cargo test` (`app/src-tauri`): 15 passed, 0 failed (new cleanup test included).

## Findings

1. **Clean exit removes all session folders including the active one.** This matches the
   previous behaviour for the active run; the app is exiting, so no conversion should be
   depending on it.
2. **Crash leftovers still use the 24-hour sweep.** Two app instances are blocked by the
   single-instance guard, so the old second-instance note is mostly theoretical now.

## Not done

- No live Stop → Start → close two-run manual observation; the helper is unit-tested and
  `lan_start` only appends the folder after QR/setup success.
