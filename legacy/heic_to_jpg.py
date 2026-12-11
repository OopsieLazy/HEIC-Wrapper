"""
heic_to_jpg.py - Batch-convert iPhone HEIC photos to full-quality JPG (or PNG).

- Converts only the still image. Live Photo video clips (.MOV) are ignored.
- Keeps the date taken, camera info and GPS (EXIF), plus the iPhone colour
  profile (Display P3), so colours don't look washed out.
- Rotation is handled automatically.
- JPGs are saved at quality 95 with no colour subsampling (4:4:4) for sharp edges.
- Converts several files at once, using all your CPU cores.
- Leaves the originals alone. Writes to a separate output folder.

Usage:
    python heic_to_jpg.py "C:\\path\\to\\photos"
    python heic_to_jpg.py "C:\\path\\to\\photos" -o "C:\\path\\to\\output" --recursive
    python heic_to_jpg.py "C:\\path\\to\\photos" --format png

Run with no arguments and it asks for the folder.
Requires:  pip install pillow pillow-heif
"""

from __future__ import annotations

import argparse
import os
import sys
import time
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path

try:
    from PIL import Image
    import pillow_heif
except ImportError:
    print("Missing libraries. Install them with:\n    pip install pillow pillow-heif")
    sys.exit(1)

HEIC_EXTS = {".heic", ".heif"}
VIDEO_EXTS = {".mov", ".mp4"}


def find_files(src: Path, recursive: bool, skip_dir: Path | None) -> tuple[list[Path], int]:
    """Return (heic_files, number_of_video_files_skipped)."""
    pattern = "**/*" if recursive else "*"
    heics, videos = [], 0
    for p in src.glob(pattern):
        if not p.is_file():
            continue
        if skip_dir is not None and skip_dir in p.parents:
            continue  # don't re-scan our own output folder
        ext = p.suffix.lower()
        if ext in HEIC_EXTS:
            heics.append(p)
        elif ext in VIDEO_EXTS:
            videos += 1
    return sorted(heics), videos


def convert_one(src_file: str, dst_file: str, fmt: str, quality: int, overwrite: bool) -> tuple[str, str]:
    """Convert a single file. Returns (status, message). Runs in a worker process."""
    pillow_heif.register_heif_opener()
    dst = Path(dst_file)
    if dst.exists() and not overwrite:
        return "skipped", f"{dst.name} already exists"
    try:
        with Image.open(src_file) as im:
            exif = im.info.get("exif")
            icc = im.info.get("icc_profile")

            if fmt == "jpg":
                if im.mode not in ("RGB", "L"):
                    im = im.convert("RGB")
                save_kwargs = dict(
                    format="JPEG",
                    quality=quality,
                    subsampling=0,   # 4:4:4 = no colour blur, crisper edges
                    optimize=True,
                )
            else:  # png
                if im.mode not in ("RGB", "RGBA", "L"):
                    im = im.convert("RGB")
                save_kwargs = dict(format="PNG", compress_level=6)

            if exif:
                save_kwargs["exif"] = exif
            if icc:
                save_kwargs["icc_profile"] = icc

            dst.parent.mkdir(parents=True, exist_ok=True)
            tmp = dst.with_name(dst.name + ".part")
            im.save(tmp, **save_kwargs)
            os.replace(tmp, dst)

        # Keep the original file date so photos sort correctly in Explorer
        st = os.stat(src_file)
        os.utime(dst, (st.st_atime, st.st_mtime))
        return "ok", dst.name
    except Exception as e:  # keep going if one file is corrupt
        try:
            Path(dst_file + ".part").unlink(missing_ok=True)
        except Exception:
            pass
        return "error", f"{Path(src_file).name}: {e}"


def main() -> None:
    ap = argparse.ArgumentParser(description="Batch convert HEIC photos to JPG/PNG.")
    ap.add_argument("folder", nargs="?", help="Folder containing .HEIC files")
    ap.add_argument("-o", "--output", help="Output folder (default: <folder>\\converted)")
    ap.add_argument("-f", "--format", choices=["jpg", "png"], default="jpg",
                    help="Output format (default: jpg)")
    ap.add_argument("-q", "--quality", type=int, default=95,
                    help="JPG quality 1-100 (default: 95, visually lossless)")
    ap.add_argument("-r", "--recursive", action="store_true",
                    help="Include subfolders (folder structure is mirrored in output)")
    ap.add_argument("--overwrite", action="store_true",
                    help="Re-convert files that already exist in the output folder")
    ap.add_argument("-w", "--workers", type=int, default=max(1, (os.cpu_count() or 2) - 1),
                    help="Files converted in parallel (default: CPU cores - 1)")
    args = ap.parse_args()

    folder = args.folder
    if not folder:
        folder = input("Paste the folder path with your HEIC photos: ").strip().strip('"')
    src = Path(folder).expanduser().resolve()
    if not src.is_dir():
        print(f"Folder not found: {src}")
        sys.exit(1)

    out = Path(args.output).expanduser().resolve() if args.output else src / "converted"
    ext = ".jpg" if args.format == "jpg" else ".png"
    quality = min(100, max(1, args.quality))

    files, videos = find_files(src, args.recursive, out)
    if not files:
        print(f"No .HEIC files found in {src}" + ("" if args.recursive else " (try --recursive)"))
        sys.exit(0)

    print(f"Found {len(files)} HEIC photo(s)" + (f", ignoring {videos} video clip(s)" if videos else ""))
    print(f"Output: {out}  |  format: {args.format.upper()}"
          + (f" q{quality}" if args.format == "jpg" else "") + f"  |  workers: {args.workers}\n")

    jobs = []
    for f in files:
        rel = f.relative_to(src).with_suffix(ext)
        jobs.append((str(f), str(out / rel)))

    # Two HEICs with the same name in different case (IMG_1.HEIC / IMG_1.heic) would collide
    seen, deduped = {}, []
    for s, d in jobs:
        key = d.lower()
        if key in seen:
            seen[key] += 1
            p = Path(d)
            d = str(p.with_name(f"{p.stem}_{seen[key]}{p.suffix}"))
        else:
            seen[key] = 0
        deduped.append((s, d))

    start = time.time()
    counts = {"ok": 0, "skipped": 0, "error": 0}
    errors = []
    total = len(deduped)
    with ProcessPoolExecutor(max_workers=args.workers) as pool:
        futures = [pool.submit(convert_one, s, d, args.format, quality, args.overwrite) for s, d in deduped]
        for i, fut in enumerate(as_completed(futures), 1):
            status, msg = fut.result()
            counts[status] += 1
            if status == "error":
                errors.append(msg)
            bar = "#" * int(30 * i / total)
            print(f"\r[{bar:<30}] {i}/{total}  ok:{counts['ok']} skipped:{counts['skipped']} "
                  f"errors:{counts['error']}", end="", flush=True)

    print(f"\n\nDone in {time.time() - start:.1f}s -> {out}")
    if counts["skipped"]:
        print(f"{counts['skipped']} already converted (use --overwrite to redo them)")
    if errors:
        print("\nThese files failed:")
        for e in errors:
            print("  -", e)


if __name__ == "__main__":
    main()
