# 04 — How it works (plain English)

## The short version

You have HEIC photos. HEIC is what iPhones save. Websites usually want JPEG. Drop Station
turns HEIC into JPEG (or WebP/PNG) on your own computer, fast, and puts the results in a
folder on your Desktop.

There are two ways to use it:

1. **Drag a folder into the app** on the PC.
2. **Open `nottco.local` on your phone** (or scan the QR) and pick photos there; they land
   on the PC.

Nothing is uploaded to the internet.

## What exists right now

Phase 1 is the conversion engine. It runs from a terminal, not a window:

```sh
heic-drop "C:\Users\you\Pictures\Photos"
heic-drop "C:\Users\you\Pictures\Photos" --format webp
heic-drop "C:\Users\you\Pictures\Photos" --format png --out "D:\Web"
```

It converts a file or a whole folder, including subfolders, and writes to
`Desktop\HEIC Converted\<timestamp>\` unless you pass `--out`.

The desktop window is built (Phase 2), and the phone upload server is built
(Phase 3). Drag-out and a real-iPhone test are still open. The engine the window and the
phone both call is the same one the terminal uses, so what you can test today is the real
product.

## Desktop: how it works now

1. **Open Drop Station.** A 300 × 210 panel appears in the bottom-right corner of
   display 1. Right-click the title bar, click `⋮`, or click the footer label to open the
   menu.
2. **Choose where it sits.** *Display* picks a monitor; *Corner* picks any of the four
   corners. The choice is remembered.
3. **Drag a folder** (or a few files) onto the panel. You can also use *Add photos…* or
   *Add folder…* in the menu.
4. **Pick a format** in the menu:
   - **JPEG** — best for websites. Quality 95, no colour blur (4:4:4).
   - **WebP** — lossless in this version, so no quality setting. Smaller than PNG.
   - **PNG** — lossless, big files. Only if you will edit them.
5. **Press Convert.** Live rows appear as each file finishes.
6. **Done.** The app shows the batch folder, e.g.
   `C:\Users\you\Desktop\HEIC Converted\2026-12-10_1432\`.
7. The results appear in a **scrollable list**. You can:
   - **drag a row out** onto the Desktop or into a folder — this **copies** the file,
     leaving the batch copy where it is (this build ships the click fallbacks first);
   - click **S** to show the file, **C** to copy its path, or **Open** for the batch
     folder.

Dragging the whole list at once is not supported on purpose. Drag the row or rows you
actually want, so a slip cannot copy 300 files somewhere unexpected.

### What lands on disk

```
Desktop\
└─ HEIC Converted\
   └─ 2026-12-10_1432\          ← one folder per batch
      ├─ IMG_3136.jpg
      ├─ IMG_3137.jpg
      └─ 2026-11-trip\          ← subfolders are mirrored
         └─ IMG_4001.jpg
```

- Original HEIC files are **never changed or deleted**.
- The repo folder is never used for output.
- File dates are copied, so sorting by date still works.
- EXIF (date, camera, GPS) and the iPhone colour profile are kept.
- Photos come out the right way up: the pixels are rotated and the EXIF orientation is
  reset to 1 so no viewer rotates them a second time.

## Phone: how it works now

1. Make sure the phone and PC are on the **same Wi-Fi**.
2. In the app, click **Phone** in the footer (or *Phone upload* in the menu).
3. A **QR code** and the link `http://nottco.local/` appear. Scan the code, or type that
   short name in the phone browser. If the name does not open, the sheet shows an IP
   fallback to try.
4. The phone opens a plain page: **Choose photos** → pick from the photo library.
5. The phone uploads each photo, one request at a time, and says “1 photo sent.”
6. The PC adds them to the list. With *Settings → Convert phone sends automatically*
   on (the default), it waits half a second for the last upload, then converts the set
   once.
7. Press **Stop** in the sheet when finished. The listener closes and the name stops
   resolving immediately.

The format and quality are the ones already selected in the desktop menu. The phone page
has no settings of its own on purpose: one place to choose, fewer mistakes.

Why a web page on the phone? Because installing a native app just to send photos is
slower than scanning a code or typing a name. The page is served by your PC, only on your
Wi-Fi. It is not a website on the internet.

### What the phone is allowed to send

- Only `.heic` and `.heif` names.
- Only files whose first bytes are a real HEIF container.
- Up to 64 MB per photo, 96 MB per request, 20 photos per request.
- At most 200 photos / 2 GB per server run.
- Files wait under `%TEMP%\dropstation-uploads\<run>\` and are renamed with the same
  safe-name rules as desktop output.
- The receiver stops after ten idle minutes, and those waiting files are deleted when the
  app closes cleanly.

Anyone on your Wi-Fi can open the page while the server is on. That is accepted on
purpose: the server can only receive photos. It has no route that returns a file, lists a
folder or runs a command.

## Optional: use it from outside the house (Phase 4)

By default the phone must be on the same Wi-Fi. If you need to send photos while away,
you can run **Cloudflare Tunnel** (`cloudflared`) on the PC. It gives a private HTTPS
address that forwards to the app.

- It is **off by default** and never starts itself.
- When it is on, a PIN is required.
- Cloudflare limits a single upload to roughly 100 MB on the free plan, so send in
  smaller batches.
- It exposes the app to the internet. Turn it off when you are done.

## Format guide

| Format | Best for | Size vs HEIC | Notes |
| --- | --- | --- | --- |
| JPEG q95 4:4:4 | websites, sharing | ~2–3× | safest, universally supported |
| WebP lossless | modern websites | ~1–1.5× | smaller than PNG, needs a modern browser |
| PNG lossless | editing, lossless archive | ~4–6× | huge; not for web pages |

Measured on a 24 MP photo: JPEG ≈ 4.7 MB, **lossless WebP ≈ 17 MB**, **PNG ≈ 29 MB**.
WebP is the lossless option when you want smaller files but no quality loss; JPEG is
still the right default for a website.

## Common questions

**A Live Photo is two files. Do I need both?**
No. The `.HEIC` is the full-quality still. The `.MOV` is a 3-second clip. Drop Station
ignores the video and converts the still. The terminal summary says how many clips it
ignored.

**The photo only exists as a `.MOV`.**
Then the full-resolution still is not there. Pulling a frame from the video gives a poor
image. Re-export it from the iPhone or iCloud instead.

**Why are JPEGs bigger than the HEICs?**
HEIC compresses harder. Quality 95 keeps the image clean. WebP lossless is smaller than
PNG, and lowering the JPEG quality is the way to cut size if you can accept softer detail.

**Why does the WebP quality option do nothing?**
This version's WebP is lossless (ADR-0008). There is no quality to set. The terminal
prints a note, and the window labels the row "Lossless".

**Can I stop sending HEIC from the iPhone?**
Yes: *Settings → Camera → Formats → Most Compatible*. The camera then shoots JPEG. But
HEIC saves space, so converting later is often better.

**Is anything uploaded?**
No. Conversion runs on your PC. The phone page is served by your PC over your own
Wi-Fi.

**Where do I find the files?**
`Desktop\HEIC Converted\`. Always. One folder per batch.

## Troubleshooting

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| "No HEIC photos found" | wrong folder, or files are `.MOV` only | point at the folder holding the `.HEIC` files |
| A file is reported failed | corrupt or not really HEIC | the rest of the batch still converts; replace that file |
| "over the ...-byte limit" | file larger than 64 MB | raise the limit in code only if the file is known-good |
| Phone cannot open the page | different Wi-Fi / guest network | join the same network; disable AP isolation |
| Page opens but send fails | firewall blocked the port | allow Drop Station on private networks |
| Photo looks washed out | colour profile dropped | report it; ICC preservation is a tested requirement |
| Photo is sideways | orientation not applied | report it with the file; rotation is tested |
| "Port in use" | another app grabbed it | the app picks the next free port automatically |
| Windows warns about the installer | unsigned app (accepted for v1, ADR-0013) | verify SHA256, then use "More info → Run anyway"; check the portable `Drop Station.exe` too |
