# `core/src/paths.rs` — where files go and how names survive

This is the security-sensitive module. Everything here assumes the filename came from a
stranger on the phone.

## `output_root()`

Lines 23–31.

- **`dirs::desktop_dir()`** — the OS-correct Desktop on Windows and on Linux desktops that
  follow XDG.
- **`.join("HEIC Converted")`** — one fixed root, as promised in ADR-0004.
- **Fallback `home_dir()/Desktop`** — covers a bare Linux session where `desktop_dir()`
  returns nothing.
- **`Err(CoreError::NoDesktop)`** — if even the home folder is unknown, the CLI tells the
  user to pass `--out` rather than guessing a write location.

## `create_batch_dir(root)`

Lines 38–57.

1. `create_dir_all(root)` — makes `HEIC Converted` on first run, harmless on later runs.
2. `ZonedDateTime::now().strftime("%Y-%m-%d_%H%M")` — local time, minute precision. `jiff`
   replaced `chrono` after `cargo audit` flagged chrono as unmaintained.
3. The `while candidate.exists()` loop adds `-2`, `-3` if a batch already exists in the same
   minute. We never reuse a folder; two runs must not mix.
4. `create_dir` (not `create_dir_all`) — if another process won the race, this fails with
   `AlreadyExists` instead of silently writing into its folder. That is the safe failure.

## `sanitize_stem(raw)`

Lines 69–86. A stem is a filename without its extension.

- **`String::with_capacity(raw.len())`** — a small allocation hint; names are short.
- **`for ch in raw.chars()`** — iterate by Unicode scalar, not bytes, so an emoji or CJK
  name is not sliced in half.
- **`matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')`** — the characters
  Windows forbids. Also `ch.is_control()`, which catches newlines and nulls.
- **`if forbidden { '_' } else { ch }`** — replace, do not delete. Replacing keeps names
  distinguishable; deleting `a/b` and `ab` would collide.
- **`trim_end_matches(['.', ' '])`** — Windows silently drops trailing dots and spaces, so
  `photo.` and `photo` would become the same file. Trimming makes the collision explicit
  before `unique_target` handles it.
- **`.chars().take(120)`** — a 120-character stem keeps the full path under the normal
  Windows 260-character limit once the batch folder and extension are added.
- **empty → `"image"`** — prevents `.jpg` (a hidden file) or an empty name.
- **`is_reserved_name`** — `CON.jpg` is not a normal file on Windows; it is a device.
  Prefixing `_` turns it into a real file.

## `is_reserved_name(stem)`

Lines 89–102.

- **`to_ascii_uppercase()`** — Windows device names are case-insensitive, so `con` is also
  reserved. ASCII is enough; these names are ASCII.
- **`CON | PRN | AUX | NUL`** — the four classic devices.
- **`strip_prefix("COM")` / `"LPT"`** — then exactly one digit `1`–`9`. `COM0` is not
  reserved and is deliberately allowed.
- **`rest.as_bytes()[0]`** — safe after `rest.len() == 1`.

## `unique_target(dir, stem, extension, used)`

Lines 109–132.

- **`counter` starts at 1** — the first name is plain `stem.ext`; later ones are
  `stem_2.ext`, `stem_3.ext`.
- **`key = name.to_ascii_lowercase()`** — `used` is case-insensitive. Without this,
  `IMG_1.jpg` and `img_1.JPG` both "fit" on Windows but are the same file.
- **`!used.contains(&key) && !path.exists()`** — two checks. `used` catches duplicates in
  this batch; `exists` catches files already on disk when the caller pointed at an existing
  folder. A hash-set-only check would overwrite a pre-existing file.
- **`used.insert(key)`** — claim the name before returning, so the next call cannot pick it.

## `ensure_within(base, path)`

Lines 141–153. **This function was a Phase 1 bug; the comment explains the fix.**

- **`path.strip_prefix(base)`** — returns the part below the batch root, or an error if the
  path is not under it at all.
- **`.components().all(|c| matches!(c, Component::Normal(_)))`** — every remaining piece
  must be a normal name. `ParentDir` (`..`), `RootDir` (`/`), `CurDir` (`.`), and `Prefix`
  (`C:`) are rejected.
- **Why not `path.starts_with(base)`?** Because `Path::starts_with` compares components and
  treats `..` as just another component. `/batch/../secret.jpg` starts with `/batch` and
  would have passed. The unit test `rejects_escape` now proves it fails.
- The check is lexical on purpose: the target does not exist yet, so `canonicalize()` is not
  available. Since every component is built by `sanitize_stem`, lexical confinement is
  enough.

## `write_atomic(target, bytes)`

Lines 161–201.

1. **`target.parent()`** — a path with no parent is not something we should write.
2. **`create_dir_all(parent)`** — creates mirrored subfolders on demand.
3. **`part_name = target + ".part"`** — the temporary name is derived from the real one, so
   a crash is easy to identify and clean up.
4. **`File::create(&part)` → `write_all` → `sync_all`** — write everything, then ask the OS
   to flush it. If any step fails, remove the `.part` and return an error.
5. **`drop(file)`** — close before renaming. On Windows an open handle blocks the rename.
6. **`fs::rename(&part, target)`** — atomic on Unix and replaces an existing file.
7. **`AlreadyExists` / `PermissionDenied` → `retry_replace`** — Windows refuses to rename
   over an existing file, and reports `PermissionDenied` when the destination is open or
   read-only. The retry is the documented Windows workaround.

## `retry_replace(part, target)`

Lines 204–222.

- **`remove_file(target)`** — if it fails with anything other than `NotFound`, the old file
  cannot be replaced; delete the `.part` and report the real error.
- **`fs::rename(part, target)`** — second attempt. If it still fails, clean up the `.part`.
- Tiny race window between remove and rename: another process could create the target in
  between. Acceptable for a personal converter writing to its own batch folder; the
  alternative (`MoveFileExW`) would need a Windows-specific dependency for no practical
  gain here.

## Tests

- forbidden characters → underscores,
- trailing dots/spaces stripped,
- empty/dots → `image`,
- reserved device names escaped, `COM0` and `console` left alone,
- 300-character stem capped at 120,
- case-insensitive collision suffixes `_2`, `_3`,
- **escape rejected** — the test that caught B1.

Every one of these is a rule that a real phone filename can violate. They are cheap tests
guarding expensive mistakes.
