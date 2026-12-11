# 04 — How it works (plain English)

## The short version

You have HEIC photos. HEIC is what iPhones save. Websites usually want JPEG. HEIC Drop
turns HEIC into JPEG (or WebP/PNG) on your own computer, fast, and puts the results in a
folder on your Desktop.

You can do it two ways:

1. **Drag a folder into the app** on the PC.
2. **Scan a QR code with your phone** and pick photos there; they land on the PC.

Nothing is uploaded to the internet.

## Desktop: step by step

1. **Open HEIC Drop.** A small window appears. It should open in under a second.
2. **Drag a folder** (or a few files) onto the window. You can also click **Choose
   folder**.
3. **Pick a format** for this batch:
   - **JPEG** — best for websites. Quality 95, no colour blur (4:4:4).
   - **WebP** — smaller files, still sharp. Good for modern sites.
   - **PNG** — lossless, big files. Only if you will edit them.
4. **Press Convert.** A progress bar and a list appear.
5. **Done.** The app shows the batch folder, e.g.
   `C:\Users\you\Desktop\HEIC Converted\2026-12-10_1432\`.
6. Click **Open folder** or **Show in folder** to find it. If drag-out is supported on
   your system, you can also drag the result straight into another app.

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
- Photos come out the right way up.

## Phone: step by step

1. Make sure the phone and PC are on the **same Wi-Fi**.
2. In the app, click **Receive from phone**.
3. A **QR code** appears. Scan it with the phone camera.
4. The phone opens a simple page: **Choose photos** → pick from the photo library.
5. Pick a format (same three choices).
6. Tap **Send**. The phone shows progress.
7. The PC shows the photos arriving and converting. They go into a new timestamped
   batch folder.
8. Click **Stop** when finished. The receiver closes.

Why a web page on the phone? Because installing a native app just to send photos is
slower than scanning a code. The page is served by your PC, only on your Wi-Fi. It is
not a website on the internet.

## Optional: use it from outside the house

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
| WebP q90 | modern websites | ~1–1.5× | smaller, needs a modern browser |
| PNG | editing, lossless archive | ~5–10× | huge; not for web pages |

## Common questions

**A Live Photo is two files. Do I need both?**
No. The `.HEIC` is the full-quality still. The `.MOV` is a 3-second clip. HEIC Drop
ignores the video and converts the still.

**The photo only exists as a `.MOV`.**
Then the full-resolution still is not there. Pulling a frame from the video gives a poor
image. Re-export it from the iPhone or iCloud instead.

**Why are JPEGs bigger than the HEICs?**
HEIC compresses harder. Quality 95 keeps the image clean; use WebP or a lower quality if
size matters.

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
| Phone cannot open the page | different Wi-Fi / guest network | join the same network; disable AP isolation |
| Page opens but send fails | firewall blocked the port | allow HEIC Drop on private networks |
| Photo looks washed out | colour profile dropped | report it; ICC preservation is a tested requirement |
| Photo is sideways | orientation not applied | report it with the file; rotation is tested |
| "Port in use" | another app grabbed it | the app picks the next free port automatically |
| Windows warns about the installer | unsigned app | expected until code-signing; use "More info → Run anyway" |
