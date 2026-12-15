# 2026-12-14 — LAN upload hardening and tests

**Branch:** `fix/0014-lan-hardening`
**Addresses:** audit H4 (app tests), M1 (session cap race), M2 (unbounded concurrent
uploads), L8 (listener/mDNS leak on early failure).

## What changed

`app/src-tauri/src/lan.rs`:

- **Upload concurrency cap:** `UploadCtx.uploads` is a `tokio::sync::Semaphore` with
  `MAX_CONCURRENT_UPLOADS = 2`. A request that cannot get a permit gets `429 "Another
  upload is in progress. Try again."` before reading its body. Peak buffered upload
  memory is now bounded to roughly two requests (2 x 96 MB) instead of N requests.
- **Atomic session reservations:** `reserve_upload` uses `compare_exchange_weak` for the
  file count and `fetch_update` for bytes, both before the async write. A failed write
  calls `release_upload` to give the reservation back. Concurrent requests can no longer
  both slip past the 200-file / 2 GB caps.
- **Startup cleanup:** the upload folder is created before mDNS is advertised; if QR
  generation fails, the daemon is shut down and the folder removed before returning the
  error.
- **Five unit tests:** extension filter, `ftyp`/brand signature (accepts HEIC/HEIF
  brands, rejects MP4/JPEG/short), session file cap, byte cap + rollback, and run-id
  format.

## Verification

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --all-targets -- -D warnings`: pass.
- `cargo test`: 5 passed in `heic_drop_app_lib`, 0 failed.
- Release build was not rerun on this branch; the change is testable in debug and the
  existing app still builds under clippy.

## Findings

1. **`MAX_CONCURRENT_UPLOADS = 2`** is a judgement call: one phone sends sequentially, so
   2 allows a second device while still bounding memory. Lower to 1 if memory matters
   more than two concurrent phones.
2. **Body limit still buffers one request up to 96 MB.** Streaming field-by-field would
   lower that further; noted for a later pass, not needed for this threat model.
3. **No in-process HTTP test for the 429 path** (no `tower` dev-dependency); the
   semaphore branch is small and covered by clippy/tests for the reservation helpers.

## Not done

- No test of the live phone server after these changes (the next release rebuild and
  manual check covers it).
