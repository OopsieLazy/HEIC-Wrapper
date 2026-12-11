# HEIC → JPG batch converter

## Quick start (Windows)
1. Unzip this folder anywhere.
2. **Drag your photo folder onto `Convert HEIC.bat`**, or double-click it and paste the folder path when it asks.
3. The first run installs `pillow` + `pillow-heif` automatically. After that it just converts.
4. The JPGs end up in a new `converted` folder inside your photo folder. Your HEICs aren't touched.

Command line:
```
py heic_to_jpg.py "C:\Users\you\Pictures\iPhone"                  # basic
py heic_to_jpg.py "C:\...\iPhone" --recursive                     # include subfolders (e.g. 202611__ folders)
py heic_to_jpg.py "C:\...\iPhone" -o "D:\Photos JPG"              # pick output folder
py heic_to_jpg.py "C:\...\iPhone" --format png                    # lossless PNG (much bigger files)
py heic_to_jpg.py "C:\...\iPhone" -q 100                          # max JPG quality
```

## What it does
- Converts **only the still photo**. `.MOV` / `.MP4` Live Photo clips are counted and ignored.
- **JPG quality 95 with 4:4:4 chroma** (no colour subsampling). By default Pillow uses 4:2:0, which softens colour edges. 4:4:4 keeps them sharp.
- Keeps **EXIF**: date taken, camera model and GPS.
- Keeps the **Display P3 colour profile**. Without it iPhone photos can look dull or washed out.
- **Rotation is handled**: libheif applies the rotation and the EXIF orientation tag is reset to 1, so nothing gets rotated twice.
- Copies the HEIC's **file date** to the JPG, so Explorer sorts them the same way.
- **Parallel**: uses all CPU cores but one. 300 photos should take well under a minute or two.
- **Safe to re-run**: files that are already converted get skipped (`--overwrite` redoes them). A corrupt file gets reported and the batch keeps going.

## Important notes
- **A Live Photo is two files**: `IMG_1234.HEIC` (the full-res still) + `IMG_1234.MOV` (the ~3 s clip). The HEIC already *is* the crisp version. You only need to convert it.
- **If a photo only exists as a `.MOV`**, the full-res still isn't in it. A frame pulled from the video is much lower quality. Re-export that photo from the iPhone or iCloud instead.
- **JPGs are bigger than HEICs**, roughly 2–3× at quality 95. If space matters, use `-q 90`. It still looks the same to the eye.
- **PNG** is lossless but huge, often 5–10× the HEIC. It's only worth it if you'll edit the photos heavily.
- **To skip HEIC from now on**, change it on the iPhone:
  - *Settings → Camera → Formats → Most Compatible*: the camera shoots JPG.
  - *Settings → Photos* (newer iOS: *Settings → Apps → Photos*) → *Transfer to Mac or PC → Automatic*: photos convert to JPG when you copy them to a PC over USB.
- **No-code alternative**: **iMazing Converter** (free, Windows/Mac, imazing.com/converter or the Microsoft Store). Drag a folder in and pick JPEG.
- **Websites** work, but with 300+ photos you'll run into free-tier limits. Most also upload your personal photos to their servers. This script and iMazing both run offline.

## Tested
Tested on sample HEICs: 14 photos, one rotated portrait, one in a subfolder, one `.MOV`, one corrupt file.
- Output is upright.
- EXIF, colour profile and 4:4:4 are present.
- File dates match.
- Re-runs skip finished files.
- The corrupt file gets reported without stopping the batch.
- PNG mode works.
