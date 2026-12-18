# `app/src-tauri/src/lan.rs` — the phone upload server

## What this file is

A small HTTP server that runs only while phone upload is on. It serves one plain HTML
page and accepts HEIC files over `multipart/form-data`. It advertises the hostname
`nottco.local` with mDNS, so a phone on the same Wi-Fi types a short name instead of an
IP:port and a long token. Built on axum 0.8, tokio, `qrcode`, `rand` and `mdns-sd`.

The important design choice: **it never trusts the phone**. A file is accepted only if the
name, the container header, the size and the count all pass. The bytes land in a per-run
temp folder, and the normal core converter handles them afterwards.

## The threat model in one paragraph

The owner accepts that any device on the LAN can upload while the listener is on. That is
safe for this tool only because the server is **upload-only**: there is no route that
reads, lists or downloads a file, no shell, no arbitrary path, and no client-chosen output
folder. The worst a stranger can do is fill a capped upload slot. That is why the token
was removed: it added friction without adding a capability the server exposes.

## Constants (lines 51–69)

| Name | Value | Why |
| --- | --- | --- |
| `MAX_FILE_BYTES` | 64 MiB | a 48 MP HEIC is nowhere near this; it blocks an accidental RAW/ISO |
| `MAX_REQUEST_BYTES` | 96 MiB | 20 photos of 4.8 MB fit; axum stops a larger body while reading |
| `MAX_FILES` | 20 | one phone picker session, bounded |
| `MAX_SESSION_FILES` | 200 | a single server run cannot be filled forever |
| `MAX_SESSION_BYTES` | 2 GiB | the disk cap for one run, in bytes |
| `IDLE_LIMIT` | 10 min | a forgotten receiver stops itself |
| `IDLE_CHECK` | 30 s | how often the watchdog wakes; cheap and quick enough |
| `STALE_AFTER` | 24 h | abandoned run folders are swept on a later start |
| `PHONE_HOST` | `"nottco.local."` | the mDNS name; the trailing dot is the DNS root |
| `PHONE_SERVICE` | `"_http._tcp.local."` | lets mDNS browsers *discover* the service too |
| `PHONE_INSTANCE` | `"Drop Station"` | the label shown in those browsers |
| `PHONE_HTML` | `include_str!("phone.html")` | the page is compiled into the binary |

`include_str!` is a compile-time read. If `phone.html` is missing or not UTF-8, the build
fails. There is no "page not found" state.

## Types

### `LanInfo` (lines 72–84)

What the page needs to draw the sheet:

- `url` — `http://nottco.local/` when mDNS works and port 80 was free, otherwise a
  `http://nottco.local:8080/` form, and if mDNS failed, the IP URL.
- `address` — the IP fallback URL (`http://192.168.2.56/`). Shown under the main link so a
  phone that cannot resolve `.local` still has a route.
- `port` — the chosen port.
- `qr_svg` — a complete `<svg>` string, ready for `innerHTML` inside the QR box.

`Serialize` + camelCase means JS receives `qrSvg`, not `qr_svg`.

### `Server`, `LanState`, `UploadCtx`

```rust
struct Server {
    info: LanInfo,
    shutdown: oneshot::Sender<()>,
    mdns: Option<ServiceDaemon>,
    run: String,
}
```

A running server is remembered by its info, the sending half of a oneshot channel, the
mDNS daemon handle, and its run id. Dropping the sender (or calling `send`) tells the axum
task to shut down; dropping the daemon stops advertising the name. The run id lets the idle
watchdog check that it is stopping the run it was created for, not a newer one.

```rust
#[derive(Default)]
pub struct LanState {
    server: Mutex<Option<Server>>,
    run_dirs: Mutex<Vec<PathBuf>>,
}
```

`None` means stopped. `Mutex` makes the toggle safe if two commands arrive at once.
`run_dirs` remembers every run folder created in this app session so a clean app exit can
delete them all, even after the server was stopped and restarted (so a quick Stop → Start
cannot orphan the previous run's staging files until the 24-hour sweep). `Default` gives
the builder a zero-value to manage.

```rust
struct UploadCtx {
    app: AppHandle,
    dir: PathBuf,
    used: Mutex<HashSet<String>>,
    files: AtomicUsize,
    bytes: AtomicU64,
    started: Instant,
    last_seen: AtomicU64,
}
```

Everything a request handler needs, shared through `Arc`:

- `app` — to emit `phone-upload` back to the page.
- `dir` — this run's temp folder.
- `used` — lowercase names already handed out, so two requests cannot pick the same target.
- `files` / `bytes` — counters for the 200-file / 2 GB session cap. Atomics because
  handlers run concurrently and the check is a cheap load, not a lock.
- `started` / `last_seen` — the idle clock. `last_seen` is milliseconds since `started`, so
  the hot path is one atomic store and the watchdog is one atomic load.

## Session reservations (`reserve_upload` / `release_upload`)

`reserve_upload` claims one file slot and its bytes **before** the async write, so two
simultaneous requests cannot both pass the 200-file / 2 GB cap. The file counter uses a
`compare_exchange_weak` loop; the byte counter uses `AtomicU64::fetch_update` to add
`size` only when the result stays within `MAX_SESSION_BYTES`. If the byte reservation
fails, the file slot is given back. `release_upload` reverses both counters when a
write fails.

Both `fetch_update` calls carry `#[allow(deprecated)]`. Rust 1.100 renamed the method to
`try_update` and CI runs `clippy -D warnings`, but `try_update` only exists since Rust
1.95 and this crate declares MSRV 1.88. The allow keeps the same logic compiling on the
declared minimum and on current stable.

## `lan_start` (lines 111–209)

The command runs in this order:

1. **Check for an existing server.** Lock, and if `Some`, return the cloned info. Starting
   twice is a no-op rather than a second port.
2. **Bind a port** with `bind_listener()`: try 80, then 8080, then let the OS pick.

```rust
for port in [80u16, 8080, 0] {
    match TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)) { … }
}
```

`0.0.0.0` means every IPv4 interface, so the phone can reach it. Port 80 keeps the URL at
`http://nottco.local/` with no port suffix. A normal Windows user can usually bind it; on
Linux it usually fails and 8080 is picked, giving `http://nottco.local:8080/`. Binding
`0.0.0.0` is also why Windows may show a firewall prompt.

3. **Hand the socket to tokio.** The std listener is made non-blocking, then converted
   with `tokio::net::TcpListener::from_std`. This moves an already-bound socket into async
   code without closing and reopening the port.
4. **Find the LAN address.** `lan_ip()` below.
5. **Advertise the name.** `advertise(ip, port)` returns `Some(daemon)` or `None`.

```rust
fn advertise(ip: IpAddr, port: u16) -> Option<ServiceDaemon> {
    let daemon = ServiceDaemon::new().ok()?;
    let service = ServiceInfo::new(
        PHONE_SERVICE, PHONE_INSTANCE, PHONE_HOST,
        ip, port, None::<HashMap<String, String>>,
    ).ok()?;
    daemon.register(service).ok()?;
    Some(daemon)
}
```

The `None` tells `mdns-sd` there are no TXT records. If any step fails, `?` returns `None`
and the caller falls back to the IP URL — a missing mDNS responder must not stop uploads.

6. **Build the URL, fallback and QR.**

```rust
let host = if mdns.is_some() { "nottco.local" } else { &ip_text };
let url = if port == 80 { format!("http://{host}/") } else { format!("http://{host}:{port}/") };
```

Port 80 is omitted because `http://nottco.local/` is the form people remember. The
`fallback` is always the IP URL; the UI shows it only when it differs from `url`.

7. **Create the temp folder.**

```rust
let run = run_id();
let root = std::env::temp_dir().join("dropstation-uploads");
clean_stale(&root);
let dir = root.join(&run);
std::fs::create_dir_all(&dir)?;
```

`clean_stale` deletes run folders older than 24 hours first, so a crash or a killed process
does not leave photos in `%TEMP%` forever. It does not touch a folder that is still fresh,
which covers a second app instance. `create_dir_all` makes the parent on first run. One
folder per run means a new session cannot mix with an old one. `run` comes from `run_id()`
and is **not** a secret; it only separates runs.

8. **Build the router.**

```rust
Router::new()
    .route("/", get(phone_page))
    .route("/upload", post(upload))
    .with_state(ctx)
    .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
```

- `/` is the only page. `/upload` is the only `POST`; there is **no** `GET` that returns a
  file.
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

10. **Start the idle watchdog.** It sleeps for `IDLE_CHECK`, asks the shared context whether
    any request arrived in the last `IDLE_LIMIT`, and stops the server if not:

```rust
if !watch_ctx.is_idle() { continue; }
if stop_if_current(&watch_app, &watch_run) {
    let _ = watch_app.emit("phone-stopped", "idle");
}
```

`stop_if_current` takes the server only when its run id still matches. That matters after a
quick Stop/Start: the old watchdog wakes up, sees a different run and exits without touching
the new listener. The page listens for `phone-stopped` and turns the **Phone** button off.

11. **Store the server and append the folder to `run_dirs`** and return the info. From
    here on, `lan_stop` can find the server and `cleanup_on_exit` can remove the folder.

## `lan_stop` (lines 211–222)

```rust
let mut guard = state.server.lock()…;
if let Some(Server { shutdown, mdns, .. }) = guard.take() {
    let _ = shutdown.send(());
    if let Some(daemon) = mdns { let _ = daemon.shutdown(); }
}
```

`take()` removes the server and leaves `None`, so a second Stop does nothing. Sending on
the channel asks the axum task to stop. `daemon.shutdown()` withdraws the mDNS record, so
the name stops resolving. Verified: after Stop, `nottco.local` no longer resolves and the
IP refuses connections.

Stopping does **not** delete the upload folder. The desktop list still points at those
files, and the user may press Convert after closing the phone sheet. Cleanup belongs to app
exit, not to Stop.

## Idle stop and cleanup

- The watchdog calls [`stop_if_current`] and then emits `phone-stopped` with `"idle"`. The
  page clears the sheet and shows “Phone upload stopped after 10 idle minutes”.
- `cleanup_on_exit(app)` is called from `RunEvent::Exit` in `lib.rs`. It takes the whole
  `LanState::run_dirs` list and removes each folder through `remove_run_dirs` (a small
  loop that ignores errors and returns how many directories were removed). The unit test
  `exit_cleanup_removes_every_previous_run_folder` creates two temp run folders with files
  and asserts both are deleted.
- `clean_stale(root)` is the crash safety net: on every start, folders older than 24 hours
  are deleted. A fresh folder is left alone so two instances cannot delete each other's
  staging copies.

Verified with a temporary 60-second limit on this machine: the log printed
`stopped after 1 idle minutes`, `curl` exited 6 (the name no longer resolved), and closing
the window removed the current run folder.

## The page

`phone_page` calls `ctx.touch()` and returns the compiled `PHONE_HTML` string. There is no
token check because there is no token; anyone on the LAN may load the form, and the form can
only upload. The page derives `/upload` from its own pathname, so it works for both the
hostname and the IP URL without duplicated URL logic. Touching here counts a page load as
activity, so a phone that opens the form does not get stopped while the user is choosing
photos.

## `upload`

```rust
let mut saved: Vec<PathBuf> = Vec::new();
let mut skipped = 0usize;
let mut limited = false;

while let Ok(Some(field)) = multipart.next_field().await {
    if saved.len() >= MAX_FILES { skipped += 1; continue; }
    let name = field.file_name().unwrap_or("photo.heic").to_string();
    let bytes = match field.bytes().await { Ok(b) => b, Err(_) => { skipped += 1; continue; } };
    if !is_heic_name(&name) || bytes.len() > MAX_FILE_BYTES || !looks_like_heic(&bytes) {
        skipped += 1; continue;
    }
    let files = ctx.files.load(Ordering::Relaxed);
    let total = ctx.bytes.load(Ordering::Relaxed);
    if files >= MAX_SESSION_FILES || total + bytes.len() as u64 > MAX_SESSION_BYTES {
        limited = true; skipped += 1; continue;
    }
    match save_upload(&ctx, &name, &bytes).await { … }
}
```

Line by line:

- `next_field()` yields one form part. The page sends one file per field.
- Once 20 are saved in one request, the rest are counted as rejected. The request body
  limit still bounds the total read.
- `file_name()` is a **hint** from the client. It is sanitised later.
- `bytes()` reads that part into memory. The 96 MB request cap bounds the peak.
- The three checks are cheap and ordered from cheapest to most expensive: name, length,
  header.
- The session cap is checked **before** the write, so a full run stops growing the disk.
  The counters are bumped only after a successful save, in `save_upload`'s caller.
- `ctx.touch()` runs at the start of the request and after every saved file, so a long
  upload keeps the idle watchdog away.

The comment about "read first, decide second" explains why the code does not `continue`
before reading: keeping the multipart stream in sync is simpler than reasoning about
axum/multer's skip behaviour. The cost is bounded by the request limit.

After the loop:

- If nothing was saved **because the session cap was hit**, return `429` with
  `"Upload limit reached for this session."`
- If nothing was saved for any other reason, return `400` with
  `"No HEIC photos were accepted (N rejected)."`
- A partial success is a `200` with `"2 saved, 1 rejected"`.
- A clean success is a `200` with `"N saved"`.

```rust
let paths: Vec<String> = saved.iter().map(|p| p.display().to_string()).collect();
let _ = ctx.app.emit("phone-upload", paths);
```

The page receives absolute paths and adds them to the same list the desktop uses. A failed
emit only means the window is closing.

## `save_upload` (lines 339–372)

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

### `is_heic_name` (lines 374–381)

Lowercase the name once, then check the two accepted extensions. Case-insensitive because
phones send `IMG_1.HEIC` and `img_1.heic`.

### `looks_like_heic` (lines 383–394)

An ISO-BMFF file starts with a 4-byte box size, then the ASCII `ftyp`, then a 4-byte major
brand. The function checks:

- at least 12 bytes,
- `bytes[4..8] == b"ftyp"`,
- `bytes[8..12]` is one of the ten HEIF brands.

This rejects a JPEG (`FF D8`), a ZIP (`PK`), a text file, and a PDF before the decoder ever
sees them. It is a sniff, not a parser: a hostile file with a valid header still goes to
the decoder, which has its own pixel and memory limits.

## Run id, IP and QR

### `run_id` (lines 396–405)

```rust
let mut bytes = [0u8; 16];
rand::thread_rng().fill_bytes(&mut bytes);
bytes.iter().map(|byte| format!("{byte:02x}")).collect()
```

16 random bytes, hex-encoded, 32 characters. It only names the temp folder so runs stay
separate. It is **not** an authentication secret and is never shown.

### `lan_ip` (lines 407–416)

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
lists that as an open warning case. The same address is handed to mDNS, so the name
resolves to the interface the phone can actually reach.

### `qr_svg` (lines 418–427)

`QrCode::new(bytes)` builds the code. `.render::<svg::Color>()` picks the SVG renderer,
`.min_dimensions(128, 128)` keeps it sharp in the sheet, `.quiet_zone(true)` adds the
required white border. The returned string starts with `<svg …>` and is inserted into the
QR box.

## What this file deliberately does not do

- No download or listing route.
- No directory browsing.
- No client-chosen output path.
- No shell, no command execution, no read of the filesystem outside the run folder.
- No decode inside the request handler; decoding stays in `core/`, after the file is
  saved.
- No telemetry; the only log lines print the port and an idle stop.

## Lines worth pausing on

- **`[80, 8080, 0]`** — the first bindable port wins; `0` lets the OS choose.
- **`from_std`** — moves a bound socket into tokio without changing the port.
- **`DefaultBodyLimit`** — the 2 MB default would reject most photos.
- **`None::<HashMap<String, String>>`** — the mDNS API wants an owned map for TXT
  properties, so an empty one is `None` with that exact type.
- **`oneshot`** — one send shuts the server down; dropping the sender does the same.
- **`daemon.shutdown()`** — the name is withdrawn with the listener, not left stale.
- **`into_os_string()` before `.part`** — path-safe even for non-UTF-8 names.
- **`unique_target` under the mutex** — the reservation, not the write, is the critical
  section.
- **`stop_if_current`** — the watchdog stops a run, not “the server”; a stale watchdog
  cannot kill a new run.
- **`cleanup_on_exit` vs `clean_stale`** — exit removes every run folder this session
  made; the next start only sweeps what a crash left behind.
