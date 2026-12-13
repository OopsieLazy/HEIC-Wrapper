# `app/src-tauri/src/lan.rs` — the phone upload server

## What this file is

A small HTTP server that runs only while phone upload is on. It serves one plain HTML
page and accepts HEIC files over `multipart/form-data`. It is built on axum 0.8, tokio,
`qrcode` and `rand`.

The important design choice: **it never trusts the phone**. A file is accepted only if the
name, the container header, the size and the count all pass. The bytes land in a per-run
temp folder, and the normal core converter handles them afterwards.

## Constants (lines 38–46)

| Name | Value | Why |
| --- | --- | --- |
| `MAX_FILE_BYTES` | 64 MiB | a 48 MP HEIC is nowhere near this; it blocks an accidental RAW/ISO |
| `MAX_REQUEST_BYTES` | 96 MiB | 20 photos of 4.8 MB fit; axum stops a larger body while reading |
| `MAX_FILES` | 20 | one phone picker session, bounded |
| `PHONE_HTML` | `include_str!("phone.html")` | the page is compiled into the binary; no file path at runtime |

`include_str!` is a compile-time read. If `phone.html` is missing or not UTF-8, the build
fails. There is no "page not found" state.

## Types

### `LanInfo` (lines 48–60)

What the page needs to draw the sheet:

- `url` — `http://192.168.2.56:61353/u/<token>/`.
- `address` — the IP alone, without the secret token.
- `port` — the chosen ephemeral port.
- `qr_svg` — a complete `<svg>` string, ready for `innerHTML` inside the QR box.

`Serialize` + camelCase means JS receives `qrSvg`, not `qr_svg`.

### `Server`, `LanState`, `UploadCtx` (lines 62–81)

```rust
struct Server {
    info: LanInfo,
    shutdown: oneshot::Sender<()>,
}
```

A running server is remembered by its info **and** by the sending half of a oneshot
channel. Dropping that sender (or calling `send`) tells the axum task to shut down.

```rust
#[derive(Default)]
pub struct LanState {
    server: Mutex<Option<Server>>,
}
```

`None` means stopped. `Mutex` makes the toggle safe if two commands arrive at once.
`Default` gives the builder a zero-value to manage.

```rust
struct UploadCtx {
    app: AppHandle,
    token: String,
    dir: PathBuf,
    used: Mutex<HashSet<String>>,
}
```

Everything a request handler needs, shared through `Arc`:

- `app` — to emit `phone-upload` back to the page.
- `token` — the one valid path token.
- `dir` — this run's temp folder.
- `used` — lowercase names already handed out, so two requests cannot pick the same
  target.

## `lan_start` (lines 83–166)

The command runs in this order:

1. **Check for an existing server.** Lock, and if `Some`, return the cloned info. Starting
   twice is a no-op rather than a second port.
2. **Make a token.** `random_token()` below.
3. **Bind a port.**

```rust
TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
```

`0.0.0.0` means every IPv4 interface, so the phone can reach it. Port `0` asks the OS for
a free ephemeral port; the next lines read back which one it chose. Binding `0.0.0.0` is
also why Windows may show a firewall prompt.

4. **Hand the socket to tokio.** The std listener is made non-blocking, then converted
   with `tokio::net::TcpListener::from_std`. This is the documented way to move an already
   bound socket into async code without closing and reopening the port.
5. **Find the LAN address.** `lan_ip()` below.
6. **Build the URL and QR.** A failure here returns an error before anything is stored.
7. **Create the temp folder.**

```rust
std::env::temp_dir().join("dropstation-uploads").join(&token)
```

`create_dir_all` is used so the parent exists on first run. One folder per token means a
new session cannot mix with an old one. The audit notes that these folders are not cleaned
up yet.

8. **Build the router.**

```rust
Router::new()
    .route("/", get(root_page))
    .route("/u/{token}", get(phone_page))
    .route("/u/{token}/", get(phone_page))
    .route("/u/{token}/upload", post(upload))
    .with_state(ctx)
    .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
```

- `{token}` is axum 0.8's path syntax (0.7 used `:token`).
- Both `/u/{token}` and `/u/{token}/` serve the page, so a user who deletes the trailing
  slash still gets the form.
- `/upload` is the only `POST`; there is **no** `GET` that returns a file.
- `with_state` shares the `Arc<UploadCtx>`.
- `DefaultBodyLimit` is raised for this server only. The default 2 MB would reject a
  normal phone photo.

9. **Spawn the server.**

```rust
let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
tauri::async_runtime::spawn(async move {
    let served = axum::serve(listener, router)
        .with_graceful_shutdown(async move { let _ = shutdown_rx.await; })
        .await;
    if let Err(error) = served { eprintln!("…: {error}"); }
});
```

`oneshot` is a one-message channel. When `lan_stop` sends `()`, `shutdown_rx.await`
finishes and axum stops accepting, closes open connections, and returns. The task is
spawned on Tauri's runtime so the command can return the URL immediately.

10. **Store the server** and return the info. From here on, `lan_stop` can find it.

## `lan_stop` (lines 168–176)

```rust
let mut guard = state.server.lock()…;
if let Some(server) = guard.take() {
    let _ = server.shutdown.send(());
}
```

`take()` removes the server and leaves `None`, so a second Stop does nothing. Sending on
the channel asks the axum task to stop. The sender is dropped when `server` goes out of
scope, which also closes the channel if the send fails.

## The two pages (lines 178–190)

- `root_page` is a one-line HTML hint for anyone who opens the bare IP and port. It has
  no token and no form.
- `phone_page` returns the compiled `PHONE_HTML` string. It takes no path argument: the
  page reads the token from its own `location.pathname`.

## `upload` (lines 192–254)

```rust
if token != ctx.token {
    return (StatusCode::NOT_FOUND, "not found").into_response();
}
```

A wrong token is indistinguishable from a missing route. This is intentional: an attacker
learns nothing about whether a server is there.

Then:

```rust
let mut saved: Vec<PathBuf> = Vec::new();
let mut skipped = 0usize;

while let Ok(Some(field)) = multipart.next_field().await {
    if saved.len() >= MAX_FILES { skipped += 1; continue; }
    let name = field.file_name().unwrap_or("photo.heic").to_string();
    let bytes = match field.bytes().await { Ok(b) => b, Err(_) => { skipped += 1; continue; } };
    if !is_heic_name(&name) || bytes.len() > MAX_FILE_BYTES || !looks_like_heic(&bytes) {
        skipped += 1; continue;
    }
    match save_upload(&ctx, &name, &bytes).await { Ok(p) => saved.push(p), Err(_) => skipped += 1 }
}
```

Line by line:

- `next_field()` yields one form part. The page sends one file per field.
- Once 20 are saved, the rest are counted as rejected. The request body limit still
  bounds the total read.
- `file_name()` is a **hint** from the client. It is sanitised later.
- `bytes()` reads that part into memory. The 96 MB request cap bounds the peak.
- The three checks are cheap and ordered from cheapest to most expensive: name, length,
  header.
- `save_upload` writes the file; a write error counts as rejected, so one bad file does
  not abort the batch.

The comment about "read first, decide second" explains why the code does not `continue`
before reading: keeping the multipart stream in sync is simpler than reasoning about
axum/multer's skip behaviour. The cost is bounded by the request limit.

After the loop:

```rust
if saved.is_empty() {
    return (StatusCode::BAD_REQUEST, "No HEIC photos were accepted (N rejected).");
}
```

An empty result is a `400` with a sentence the phone user can read. A partial success is a
`200` with `"2 saved, 1 rejected"`.

```rust
let paths: Vec<String> = saved.iter().map(|p| p.display().to_string()).collect();
let _ = ctx.app.emit("phone-upload", paths);
```

The page receives absolute paths and adds them to the same list the desktop uses. A failed
emit only means the window is closing.

## `save_upload` (lines 256–289)

1. **Stem** — `Path::new(name).file_stem()`, fallback `"photo"`. This strips the extension
   and, on Windows, any `C:\fakepath\` prefix.
2. **Clean the stem** — `paths::sanitize_stem`, the same function the converter uses:
   forbidden characters become `_`, trailing dots/spaces are removed, 120-char cap,
   reserved device names get `_`, empty becomes `image`.
3. **Extension** — `.heif` stays `.heif`; everything else accepted is `.heic`. The name
   was already checked, so this cannot invent a new type.
4. **Reserve a name under the lock.**

```rust
let target = {
    let mut used = ctx.used.lock()…;
    paths::unique_target(&ctx.dir, &stem, extension, &mut used)
};
```

`unique_target` checks both the in-memory set and the filesystem, then inserts the chosen
lowercase name. Holding the mutex for that whole step is what prevents two concurrent
requests from choosing `IMG_1.heic` before either file exists.

5. **Write through `.part`.**

```rust
let mut part_name = target.clone().into_os_string();
part_name.push(".part");
let part = PathBuf::from(part_name);
tokio::fs::write(&part, bytes).await?;
tokio::fs::rename(&part, &target).await?;
```

A crash mid-write leaves `IMG_1.heic.part`, never a truncated `IMG_1.heic`. The rename is
the atomic publish step. On failure the `.part` is removed.

## The validators

### `is_heic_name` (lines 291–295)

Lowercase the name once, then check the two accepted extensions. Case-insensitive because
phones send `IMG_1.HEIC` and `img_1.heic`.

### `looks_like_heic` (lines 297–310)

An ISO-BMFF file starts with a 4-byte box size, then the ASCII `ftyp`, then a 4-byte major
brand. The function checks:

- at least 12 bytes,
- `bytes[4..8] == b"ftyp"`,
- `bytes[8..12]` is one of the ten HEIF brands.

This rejects a JPEG (`FF D8`), a ZIP (`PK`), a text file, and a PDF before the decoder ever
sees them. It is a sniff, not a parser: a hostile file with a valid header still goes to
the decoder, which has its own pixel and memory limits.

## Token, IP and QR

### `random_token` (lines 312–317)

```rust
let mut bytes = [0u8; 16];
rand::thread_rng().fill_bytes(&mut bytes);
bytes.iter().map(|byte| format!("{byte:02x}")).collect()
```

16 bytes = 128 bits. `ThreadRng` in `rand` 0.8 is a CSPRNG (ChaCha12), not a timestamp.
Hex keeps the URL copy-pasteable (`[0-9a-f]`). The result is 32 characters.

### `lan_ip` (lines 319–332)

```rust
UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
    .and_then(|socket| {
        socket.connect((Ipv4Addr::new(8, 8, 8, 8), 80))?;
        socket.local_addr()
    })
    .map(|address| address.ip())
    .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
```

A UDP `connect` sends no packet. It asks the OS: "which local address would you use to
reach 8.8.8.8?" That is normally the Wi-Fi/Ethernet address a phone on the same network
can reach. Without a route it falls back to `127.0.0.1`, which no phone can use; the audit
lists that as an open warning case.

### `qr_svg` (lines 334–343)

`QrCode::new(bytes)` builds the code. `.render::<svg::Color>()` picks the SVG renderer,
`.min_dimensions(128, 128)` keeps it sharp in the sheet, `.quiet_zone(true)` adds the
required white border. The returned string starts with `<svg …>` and is inserted into the
QR box.

## What this file deliberately does not do

- No download or listing route.
- No directory browsing.
- No client-chosen output path.
- No decode inside the request handler; decoding stays in `core/`, after the file is
  saved.
- No telemetry; the only log line prints the port.

## Lines worth pausing on

- **`0` as a port** — the OS chooses; read it back with `local_addr`.
- **`from_std`** — moves a bound socket into tokio without changing the port.
- **`DefaultBodyLimit`** — the 2 MB default would reject most photos.
- **`{token}`** — axum 0.8 syntax; `:token` is the older form.
- **`oneshot`** — one send shuts the server down; dropping the sender does the same.
- **`into_os_string()` before `.part`** — path-safe even for non-UTF-8 names.
- **`unique_target` under the mutex** — the reservation, not the write, is the critical
  section.
