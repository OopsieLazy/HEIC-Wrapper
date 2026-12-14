# `app/src-tauri/src/phone.html` — the phone page

## What this file is

The page a phone opens after scanning the QR code, or types `http://nottco.local/`. It is
one self-contained HTML file: markup, a few CSS rules, and about 80 lines of ES5. No
framework, no bundler, no remote asset. `lan.rs` compiles it into the binary with
`include_str!`.

The owner asked for a "super basic pre-AI HTML page with minimal JS". That is why it looks
like a page from 2012 and not like a landing page.

## Markup

```html
<h1>Drop Station</h1>
<p>Pick the HEIC photos from this phone. They go straight to the desktop.</p>

<label class="pick" for="files">Choose photos</label>
<input id="files" type="file" accept=".heic,.heif,image/heic,image/heif" multiple />

<p id="status" role="status">No photos sent yet.</p>
<ul id="errors"></ul>
```

- **`<label for="files">`** is the big button. Tapping a label activates its input, which
  is more reliable on mobile than styling the file input itself.
- **`accept`** filters the picker, but it is only a hint. The server re-checks the name and
  the bytes.
- **`multiple`** allows a whole selection in one picker session.
- **`role="status"`** makes screen readers announce changes without moving focus.
- **`<ul id="errors">`** starts empty and only grows on failure.

The input itself is hidden with CSS (`clip`, 1×1 px), not `display: none`, because some
mobile browsers refuse to open a picker for a `display: none` input.

## CSS

Hard colours only:

```css
:root { --bg: #0a0a0b; --accent: #ffb000; --ok: #4ade80; --err: #ff5d5d; }
```

- One amber action, green success, red error. No gradients, no glow.
- `color-scheme: dark` tells the browser to draw its own controls dark.
- `body { max-width: 520px; margin: 0 auto; }` keeps the page readable on a tablet as well
  as a phone.
- `#files` uses the clip trick above.
- The `.pick` label is the only large target: 18 px padding, 18 px bold text.

## The script

```js
(function () {
  "use strict";
  …
})();
```

An IIFE keeps every variable out of the global scope. `"use strict"` catches accidental
globals and silent assignment failures. Both are old-school on purpose: this must run in
any phone browser, including old Android WebViews.

### State

```js
var queue = [];
var total = 0;
var done = 0;
var failed = 0;
```

- `queue` holds the files not yet sent.
- `total` is the selection size, fixed at pick time.
- `done` / `failed` count finished requests.

No state library. These four variables are all the page needs.

### The upload URL

```js
var uploadUrl = location.pathname.replace(/\/?$/, "/") + "upload";
```

The page is served at `/`, so the `POST` route is `/upload`. Deriving it from the pathname
instead of hard-coding means the same page also works if it is ever mounted under a prefix.

- `location.pathname` never includes the query string or fragment.
- `replace(/\/?$/, "/")` normalises a path with or without a trailing slash to end in
  exactly one.
- Appending `"upload"` gives a **relative** URL.

Hard-coding `"/upload"` would also work today, but the relative form keeps the page
independent of the route. It is one line and one less thing to change if the route moves.

### Helpers

```js
function setStatus(text, kind) {
  statusEl.textContent = text;
  statusEl.className = kind || "";
}

function addError(text) {
  var line = document.createElement("li");
  line.textContent = text;
  errorsEl.appendChild(line);
}
```

`textContent`, never `innerHTML`, for anything that came from a file name or the server.
That is the whole XSS defence on this page.

### `uploadNext`

```js
function uploadNext() {
  if (queue.length === 0) {
    if (total === 0) return;
    if (failed > 0) setStatus(done + " sent, " + failed + " failed.", "err");
    else setStatus(done + (done === 1 ? " photo sent." : " photos sent."), "ok");
    input.value = "";
    return;
  }

  var file = queue.shift();
  var number = total - queue.length;
  setStatus("Sending " + number + " of " + total + " — " + file.name, "");
  …
}
```

- When the queue is empty, it writes the final sentence and clears `input.value` so the
  same file can be chosen again. Without that reset, picking the same photo twice fires no
  `change` event.
- `number = total - queue.length` works because one item was just shifted: with 3 selected
  and 1 shifted, `3 - 2 = 1`.
- The status line includes the file name so a slow upload is not a silent spinner.

One XHR per file:

```js
var data = new FormData();
data.append("file", file, file.name);

var xhr = new XMLHttpRequest();
xhr.open("POST", uploadUrl, true);

xhr.onload = function () {
  if (xhr.status >= 200 && xhr.status < 300) {
    done += 1;
  } else {
    failed += 1;
    addError(file.name + " — " + String(xhr.responseText || "rejected").slice(0, 120));
  }
  uploadNext();
};

xhr.onerror = function () {
  failed += 1;
  addError(file.name + " — network error");
  uploadNext();
};

xhr.send(data);
```

- `FormData` sets the multipart boundary header for us. Never set `Content-Type` by hand;
  it would drop the boundary.
- `xhr.open(..., true)` is asynchronous, so the page stays responsive.
- `onload` runs for every HTTP status, including 400 and 404. The `status >= 200 && < 300`
  test is the success check.
- `onerror` only fires for network failures (server stopped, Wi-Fi dropped).
- Both callbacks call `uploadNext()`, so the queue always advances, even after a failure.
  A rejected photo does not block the rest.
- `slice(0, 120)` stops a long server message from filling the screen.

Sequential, not parallel, on purpose: one request at a time keeps the progress line
honest, avoids 20 simultaneous sockets on a phone, and matches the server's per-request
model.

### The change handler

```js
input.addEventListener("change", function () {
  var files = input.files;
  if (!files || files.length === 0) return;

  queue = Array.prototype.slice.call(files);
  total = queue.length;
  done = 0;
  failed = 0;
  errorsEl.innerHTML = "";
  setStatus("Starting…", "");
  uploadNext();
});
```

- `input.files` is a `FileList`, not an array. `Array.prototype.slice.call` is the ES5 way
  to copy it; `Array.from` would be shorter but is newer.
- Counters reset per selection.
- `errorsEl.innerHTML = ""` is safe because it writes a fixed empty string, not data.
- `uploadNext()` starts the chain; each callback starts the next.

## Failure modes the page shows

| Situation | What the user sees |
| --- | --- |
| Server stopped mid-upload | `photo.HEIC — network error` |
| Request over the session cap | `photo.HEIC — Upload limit reached for this session.` |
| Renamed non-HEIC | `photo.HEIC — No HEIC photos were accepted (1 rejected).` |
| Some photos good, some bad | “2 sent, 1 failed.” plus one red line per bad file |

The page does not retry. A retry loop can hammer a server that is gone; the user can pick
the file again.

## What it deliberately does not do

- No format or quality setting. The desktop menu owns those.
- No preview of the selected photo.
- No camera capture (`capture` attribute); this is for photos already in the library.
- No progress bar, only a text line. Bytes-level progress would need `xhr.upload.onprogress`
  and more code than the job needs.
- No service worker, no cache, no analytics.

## Lines worth pausing on

- **`label for="files"`** — the tap target is the label, not the hidden input.
- **`clip: rect(0 0 0 0)`** — hides the input without disabling it.
- **`location.pathname.replace(/\/?$/, "/")`** — builds the upload URL relative to the page
  path instead of hard-coding a route.
- **`total - queue.length`** — the current index after `shift()`.
- **`onload` vs `onerror`** — HTTP errors are `onload`; only network failures are
  `onerror`.
- **`input.value = ""`** — lets the same file be selected again.
