//! Phone upload over the local network.
//!
//! The desktop app opens one TCP port on every interface, serves a plain HTML
//! page, and accepts `multipart/form-data` posts. It advertises the name
//! `nottco.local` with mDNS, so a phone on the same Wi-Fi can type
//! `http://nottco.local/` instead of reading an IP address and a long token.
//!
//! **Threat model:** the owner accepts that any device on the LAN can upload
//! while the server is on. This is safe for the stated goal because the server
//! is **upload-only**:
//!
//! - there is no route that reads, lists or downloads a file,
//! - there is no shell, no arbitrary path and no client-chosen output folder,
//! - only `.heic` / `.heif` names are accepted,
//! - the first bytes must be a real ISO-BMFF `ftyp` box with a HEIF brand,
//! - each file is capped at 64 MB and one request at 96 MB,
//! - at most 20 files are kept per request,
//! - a run accepts at most 200 files / 2 GB in total,
//! - the name goes through [`heic_drop_core::paths::sanitize_stem`] and
//!   [`heic_drop_core::paths::unique_target`].
//!
//! The remaining risk is abuse of the upload slot (spam, disk and CPU use), not
//! access to the computer. The server is off until the user turns it on, and
//! `Stop` closes the listener immediately.

use axum::{
    extract::{DefaultBodyLimit, Multipart, Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use heic_drop_core::paths;
use mdns_sd::{ServiceDaemon, ServiceInfo};
use qrcode::{render::svg, QrCode};
use rand::RngCore;
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr, TcpListener, UdpSocket},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{oneshot, Semaphore};

/// Largest single photo accepted, in bytes.
const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;
/// Largest whole request accepted, in bytes. Twenty photos of 4.8 MB fit.
const MAX_REQUEST_BYTES: usize = 96 * 1024 * 1024;
/// Largest number of photos kept from one request.
const MAX_FILES: usize = 20;
/// Most photos accepted across one server run.
const MAX_SESSION_FILES: usize = 200;
/// Most bytes accepted across one server run (2 GB).
const MAX_SESSION_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// At most this many upload requests are read and written at once. Each request
/// can buffer up to [`MAX_REQUEST_BYTES`], so this bounds peak upload memory.
const MAX_CONCURRENT_UPLOADS: usize = 2;

/// Stop an unused receiver after ten minutes. A phone that is still sending
/// touches the clock for every request.
const IDLE_LIMIT: Duration = Duration::from_secs(10 * 60);
/// How often the idle watchdog wakes up.
const IDLE_CHECK: Duration = Duration::from_secs(30);
/// Leave upload folders from a crashed run alone for a day, then remove them.
const STALE_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// The mDNS hostname. The trailing dot is the DNS root, as mDNS requires.
const PHONE_HOST: &str = "nottco.local.";
/// The service type a browser can discover.
const PHONE_SERVICE: &str = "_http._tcp.local.";
/// The instance name shown in mDNS browsers.
const PHONE_INSTANCE: &str = "Drop Station";

/// The phone page, compiled into the binary.
const PHONE_HTML: &str = include_str!("phone.html");

/// What the desktop needs to show the QR code and the address.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanInfo {
    /// The short URL a phone should try first.
    pub url: String,
    /// The IP URL, shown as a fallback if `nottco.local` does not resolve.
    pub address: String,
    /// The chosen port.
    pub port: u16,
    /// A complete `<svg>` element, ready to insert into the page.
    pub qr_svg: String,
}

/// One running server. Dropping the sender asks the axum task to stop; the
/// mDNS daemon is shut down explicitly in `lan_stop`.
struct Server {
    info: LanInfo,
    shutdown: oneshot::Sender<()>,
    mdns: Option<ServiceDaemon>,
    /// Identifies this run to the idle watchdog.
    run: String,
}

/// Tauri-managed state: either one server or none, plus every temp folder
/// created by a server run in this app session so a clean exit can remove all
/// of them (even if the user stopped and restarted the receiver).
#[derive(Default)]
pub struct LanState {
    server: Mutex<Option<Server>>,
    run_dirs: Mutex<Vec<PathBuf>>,
}

/// Everything an upload handler needs, shared across requests.
struct UploadCtx {
    app: AppHandle,
    dir: PathBuf,
    /// Names already handed out in this run, lowercase.
    used: Mutex<HashSet<String>>,
    /// Files accepted in this run, for the session cap.
    files: AtomicUsize,
    /// Bytes accepted in this run, for the session cap.
    bytes: AtomicU64,
    /// When this run started; the idle clock counts from here.
    started: Instant,
    /// Milliseconds since `started` at the last request.
    last_seen: AtomicU64,
    /// Permits for requests that are currently reading and writing uploads.
    uploads: Arc<Semaphore>,
}

impl UploadCtx {
    /// Mark the receiver as used, so the idle watchdog does not stop it.
    fn touch(&self) {
        let millis = self.started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        self.last_seen.store(millis, Ordering::Relaxed);
    }

    /// True when no request has arrived for [`IDLE_LIMIT`].
    fn is_idle(&self) -> bool {
        let now = self.started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        now.saturating_sub(self.last_seen.load(Ordering::Relaxed)) >= IDLE_LIMIT.as_millis() as u64
    }
}

/// Reserve one file slot and its byte count before the upload is written.
///
/// The counters are compared and updated atomically, so two simultaneous
/// requests cannot both slip past a session cap.
fn reserve_upload(files: &AtomicUsize, bytes: &AtomicU64, size: u64) -> bool {
    let mut current = files.load(Ordering::Relaxed);
    loop {
        if current >= MAX_SESSION_FILES {
            return false;
        }
        match files.compare_exchange_weak(current, current + 1, Ordering::AcqRel, Ordering::Relaxed)
        {
            Ok(_) => break,
            Err(actual) => current = actual,
        }
    }

    // Rust 1.100 deprecates `fetch_update` in favour of `try_update`, which only
    // exists since Rust 1.95. Keep the deprecated name for our declared MSRV 1.88.
    #[allow(deprecated)]
    let added = bytes.fetch_update(Ordering::AcqRel, Ordering::Relaxed, |total| {
        let next = total.saturating_add(size);
        if next > MAX_SESSION_BYTES {
            None
        } else {
            Some(next)
        }
    });
    match added {
        Ok(_) => true,
        Err(_) => {
            files.fetch_sub(1, Ordering::AcqRel);
            false
        }
    }
}

/// Give back a reservation when the file could not be saved.
fn release_upload(files: &AtomicUsize, bytes: &AtomicU64, size: u64) {
    files.fetch_sub(1, Ordering::AcqRel);
    // Same MSRV note as `reserve_upload`.
    #[allow(deprecated)]
    let _ = bytes.fetch_update(Ordering::AcqRel, Ordering::Relaxed, |total| {
        Some(total.saturating_sub(size))
    });
}

/// Start the phone server, or return the running one.
///
/// Tries port 80 first so the URL needs no port, then 8080, then an ephemeral
/// port. It registers `nottco.local` with mDNS; if that fails, the returned URL
/// falls back to the LAN IP and the server still works. The first start may
/// trigger a Windows Firewall prompt for TCP and UDP 5353.
#[tauri::command]
pub async fn lan_start(
    app: AppHandle,
    state: tauri::State<'_, LanState>,
) -> Result<LanInfo, String> {
    {
        let guard = state.server.lock().map_err(|_| "phone state is poisoned")?;
        if let Some(server) = guard.as_ref() {
            return Ok(server.info.clone());
        }
    }

    let listener = bind_listener()?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("could not prepare the port: {error}"))?;
    let port = listener
        .local_addr()
        .map_err(|error| format!("could not read the port: {error}"))?
        .port();
    let listener = tokio::net::TcpListener::from_std(listener)
        .map_err(|error| format!("could not hand the port to tokio: {error}"))?;

    let ip = lan_ip();

    // One folder per server run. The id only names the folder; it is not an
    // authentication secret. A new run never mixes with an old one. Create it
    // before advertising so a failed setup cannot leave an mDNS name behind.
    let run = run_id();
    let root = std::env::temp_dir().join("dropstation-uploads");
    clean_stale(&root);
    let dir = root.join(&run);
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("could not create the upload folder: {error}"))?;

    let mdns = advertise(ip, port);
    let ip_text = ip.to_string();
    let host = if mdns.is_some() {
        PHONE_HOST.trim_end_matches('.')
    } else {
        ip_text.as_str()
    };
    let url = if port == 80 {
        format!("http://{host}/")
    } else {
        format!("http://{host}:{port}/")
    };
    let fallback = if port == 80 {
        format!("http://{ip_text}/")
    } else {
        format!("http://{ip_text}:{port}/")
    };
    let qr_svg = match qr_svg(&url) {
        Ok(svg) => svg,
        Err(error) => {
            if let Some(daemon) = mdns {
                let _ = daemon.shutdown();
            }
            let _ = std::fs::remove_dir_all(&dir);
            return Err(error);
        }
    };

    let ctx = Arc::new(UploadCtx {
        app: app.clone(),
        dir: dir.clone(),
        used: Mutex::new(HashSet::new()),
        files: AtomicUsize::new(0),
        bytes: AtomicU64::new(0),
        started: Instant::now(),
        last_seen: AtomicU64::new(0),
        uploads: Arc::new(Semaphore::new(MAX_CONCURRENT_UPLOADS)),
    });

    let router = Router::new()
        .route("/", get(phone_page))
        .route("/upload", post(upload))
        .with_state(ctx.clone())
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
        .layer(middleware::from_fn(security_headers));

    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    tauri::async_runtime::spawn(async move {
        let served = axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .await;
        if let Err(error) = served {
            eprintln!("Drop Station phone server stopped: {error}");
        }
    });

    // The watchdog owns no lock while it sleeps and only stops a server whose
    // run id still matches, so a quick Stop/Start cannot be hit by an old one.
    let watch_ctx = ctx.clone();
    let watch_app = app.clone();
    let watch_run = run.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(IDLE_CHECK).await;
            if !watch_ctx.is_idle() {
                continue;
            }
            if stop_if_current(&watch_app, &watch_run) {
                println!(
                    "Drop Station phone server stopped after {} idle minutes",
                    IDLE_LIMIT.as_secs() / 60
                );
                let _ = watch_app.emit("phone-stopped", "idle");
            }
            break;
        }
    });

    let info = LanInfo {
        url,
        address: fallback,
        port,
        qr_svg,
    };
    println!("Drop Station phone server listening on port {port}");

    let mut guard = state.server.lock().map_err(|_| "phone state is poisoned")?;
    *guard = Some(Server {
        info: info.clone(),
        shutdown: shutdown_tx,
        mdns,
        run,
    });
    drop(guard);
    if let Ok(mut dirs) = state.run_dirs.lock() {
        dirs.push(dir);
    }
    Ok(info)
}

/// Stop the phone server. Safe to call when it is already stopped.
#[tauri::command]
pub fn lan_stop(state: tauri::State<'_, LanState>) -> Result<(), String> {
    let mut guard = state.server.lock().map_err(|_| "phone state is poisoned")?;
    if let Some(Server { shutdown, mdns, .. }) = guard.take() {
        let _ = shutdown.send(());
        if let Some(daemon) = mdns {
            let _ = daemon.shutdown();
        }
    }
    Ok(())
}

/// Stop the server only if it is still the run that asked. The idle watchdog
/// uses this so it cannot stop a newer run after a quick Stop/Start.
fn stop_if_current(app: &AppHandle, run: &str) -> bool {
    let state = app.state::<LanState>();
    let Ok(mut guard) = state.server.lock() else {
        return false;
    };
    if guard.as_ref().map(|server| server.run.as_str()) != Some(run) {
        return false;
    }
    if let Some(Server { shutdown, mdns, .. }) = guard.take() {
        let _ = shutdown.send(());
        if let Some(daemon) = mdns {
            let _ = daemon.shutdown();
        }
    }
    true
}

/// Remove every temp folder this app session created when it exits cleanly.
///
/// The files are only staging copies: the phone page was the input, and the
/// converted output lives under the user's chosen folder. A crash can leave
/// folders behind; [`clean_stale`] sweeps those on the next start. We keep a
/// list rather than only the latest folder so Stop → Start does not orphan the
/// previous run's staging files until the 24-hour sweep.
pub fn cleanup_on_exit(app: &AppHandle) {
    let state = app.state::<LanState>();
    let dirs = state
        .run_dirs
        .lock()
        .ok()
        .map(|mut guard| std::mem::take(&mut *guard))
        .unwrap_or_default();
    remove_run_dirs(dirs);
}

/// Remove a list of staging folders, ignoring errors. Returns how many were
/// removed so the unit test can prove every folder in the list is handled.
fn remove_run_dirs(dirs: Vec<PathBuf>) -> usize {
    let mut removed = 0;
    for dir in dirs {
        if std::fs::remove_dir_all(dir).is_ok() {
            removed += 1;
        }
    }
    removed
}

/// Delete upload folders older than [`STALE_AFTER`]. This leaves a currently
/// running folder (or a second instance's folder) alone.
fn clean_stale(root: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let now = std::time::SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age >= STALE_AFTER);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Bind the first free port from the preferred list.
///
/// Port 80 makes the URL just `http://nottco.local/`. On Windows that normally
/// works for a normal user; on Linux it will usually fail and 8080 is used.
fn bind_listener() -> Result<TcpListener, String> {
    let mut last_error = String::new();
    for port in [80u16, 8080, 0] {
        match TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)) {
            Ok(listener) => return Ok(listener),
            Err(error) => last_error = error.to_string(),
        }
    }
    Err(format!("could not open a port: {last_error}"))
}

/// Publish `nottco.local` for this run. A failure is not fatal: the caller
/// falls back to the IP URL.
fn advertise(ip: IpAddr, port: u16) -> Option<ServiceDaemon> {
    let daemon = ServiceDaemon::new().ok()?;
    let service = ServiceInfo::new(
        PHONE_SERVICE,
        PHONE_INSTANCE,
        PHONE_HOST,
        ip,
        port,
        None::<HashMap<String, String>>,
    )
    .ok()?;
    daemon.register(service).ok()?;
    Some(daemon)
}

/// The phone page. There is no token: the server is intentionally open to the
/// LAN, and it has no route that exposes the computer.
async fn phone_page(State(ctx): State<Arc<UploadCtx>>) -> Html<&'static str> {
    ctx.touch();
    Html(PHONE_HTML)
}

/// Add the headers that apply to every phone-server response.
///
/// The page is self-contained (inline style and one inline script), so the
/// policy allows inline style/script but nothing from another origin. Responses
/// are never cached and never treated as a sniffed type. This is the phone
/// server equivalent of the CSP set for the desktop page in `tauri.conf.json`.
async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
             connect-src 'self'; img-src 'self' data:; base-uri 'none'; \
             form-action 'self'; frame-ancestors 'none'",
        ),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Receive one multipart request of photos.
async fn upload(State(ctx): State<Arc<UploadCtx>>, mut multipart: Multipart) -> Response {
    ctx.touch();
    let Ok(_permit) = ctx.uploads.clone().try_acquire_owned() else {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Another upload is in progress. Try again.",
        )
            .into_response();
    };
    let mut saved: Vec<PathBuf> = Vec::new();
    let mut skipped = 0usize;
    let mut limited = false;

    while let Ok(Some(field)) = multipart.next_field().await {
        if saved.len() >= MAX_FILES {
            skipped += 1;
            continue;
        }

        let name = field.file_name().unwrap_or("photo.heic").to_string();
        // Read first, decide second. Dropping a field without draining it can
        // leave the multipart stream mid-file; reading keeps it in sync.
        let bytes = match field.bytes().await {
            Ok(bytes) => bytes,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };

        if !is_heic_name(&name) || bytes.len() > MAX_FILE_BYTES || !looks_like_heic(&bytes) {
            skipped += 1;
            continue;
        }

        let byte_count = bytes.len() as u64;
        if !reserve_upload(&ctx.files, &ctx.bytes, byte_count) {
            limited = true;
            skipped += 1;
            continue;
        }

        match save_upload(&ctx, &name, &bytes).await {
            Ok(path) => {
                ctx.touch();
                saved.push(path);
            }
            Err(_) => {
                release_upload(&ctx.files, &ctx.bytes, byte_count);
                skipped += 1;
            }
        }
    }

    if saved.is_empty() {
        if limited {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                "Upload limit reached for this session.",
            )
                .into_response();
        }
        let text = if skipped == 0 {
            "No photos were uploaded.".to_string()
        } else {
            format!("No HEIC photos were accepted ({skipped} rejected).")
        };
        return (StatusCode::BAD_REQUEST, text).into_response();
    }

    let paths: Vec<String> = saved
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    let _ = ctx.app.emit("phone-upload", paths);

    let text = if skipped == 0 {
        format!("{} saved", saved.len())
    } else {
        format!("{} saved, {} rejected", saved.len(), skipped)
    };
    (StatusCode::OK, text).into_response()
}

/// Write one untrusted upload through a `.part` file.
async fn save_upload(ctx: &UploadCtx, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let raw_stem = std::path::Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("photo");
    let stem = paths::sanitize_stem(raw_stem);
    let extension = if name.to_ascii_lowercase().ends_with(".heif") {
        "heif"
    } else {
        "heic"
    };

    // Reserve the name while holding the lock, so two requests cannot pick
    // the same target before either file exists.
    let target = {
        let mut used = ctx.used.lock().map_err(|_| "upload list is poisoned")?;
        paths::unique_target(&ctx.dir, &stem, extension, &mut used)
    };

    let mut part_name = target.clone().into_os_string();
    part_name.push(".part");
    let part = PathBuf::from(part_name);

    tokio::fs::write(&part, bytes)
        .await
        .map_err(|error| format!("could not write the upload: {error}"))?;
    tokio::fs::rename(&part, &target).await.map_err(|error| {
        let _ = std::fs::remove_file(&part);
        format!("could not finish the upload: {error}")
    })?;

    Ok(target)
}

/// True when the name ends in a HEIC or HEIF extension.
fn is_heic_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".heic") || lower.ends_with(".heif")
}

/// Check the ISO-BMFF header: a box size, then `ftyp`, then a HEIF brand.
///
/// This is not a full parser. It is enough to reject a JPEG, a ZIP or a text
/// file that was renamed to `.heic`.
fn looks_like_heic(bytes: &[u8]) -> bool {
    if bytes.len() < 12 || &bytes[4..8] != b"ftyp" {
        return false;
    }
    let brand = &bytes[8..12];
    const BRANDS: [&[u8; 4]; 10] = [
        b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"hevm", b"hevs", b"mif1", b"msf1",
    ];
    BRANDS.iter().any(|known| brand == known.as_slice())
}

/// 16 random bytes as 32 lowercase hex characters, used only to name the
/// per-run temp folder. It is not an authentication secret.
fn run_id() -> String {
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Best-effort local IPv4 address.
///
/// Connecting a UDP socket sends no packet; it only makes the OS choose the
/// interface it would use for the internet, which is the address a phone on
/// the same Wi-Fi can reach. Without a route, fall back to loopback.
fn lan_ip() -> IpAddr {
    UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|socket| {
            socket.connect((Ipv4Addr::new(8, 8, 8, 8), 80))?;
            socket.local_addr()
        })
        .map(|address| address.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

/// Render a URL as a complete SVG QR code.
fn qr_svg(text: &str) -> Result<String, String> {
    let code = QrCode::new(text.as_bytes())
        .map_err(|error| format!("could not build the QR code: {error}"))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(128, 128)
        .quiet_zone(true)
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heic_names_accept_heic_and_heif_only() {
        assert!(is_heic_name("photo.heic"));
        assert!(is_heic_name("PHOTO.HEIC"));
        assert!(is_heic_name("photo.heif"));
        assert!(!is_heic_name("photo.jpg"));
        assert!(!is_heic_name("photo.heic.exe"));
        assert!(!is_heic_name("heic"));
    }

    #[test]
    fn heic_signature_accepts_heif_brands_and_rejects_other_files() {
        let mut header = [0u8; 12];
        header[4..8].copy_from_slice(b"ftyp");
        for brand in [b"heic", b"heix", b"hevc", b"hevx", b"mif1", b"msf1"] {
            header[8..12].copy_from_slice(brand);
            assert!(looks_like_heic(&header), "brand {:?}", brand);
        }
        header[8..12].copy_from_slice(b"mp42");
        assert!(!looks_like_heic(&header));
        assert!(!looks_like_heic(b"\xff\xd8\xff\xe0not a heic"));
        assert!(!looks_like_heic(&header[..11]));
    }

    #[test]
    fn session_file_cap_is_enforced() {
        let files = AtomicUsize::new(0);
        let bytes = AtomicU64::new(0);
        for _ in 0..MAX_SESSION_FILES {
            assert!(reserve_upload(&files, &bytes, 1));
        }
        assert!(!reserve_upload(&files, &bytes, 1));
        assert_eq!(files.load(Ordering::Relaxed), MAX_SESSION_FILES);
        assert_eq!(bytes.load(Ordering::Relaxed), MAX_SESSION_FILES as u64);
    }

    #[test]
    fn session_byte_cap_and_release_are_exact() {
        let files = AtomicUsize::new(0);
        let bytes = AtomicU64::new(MAX_SESSION_BYTES - 5);
        assert!(reserve_upload(&files, &bytes, 5));
        assert!(!reserve_upload(&files, &bytes, 1));
        release_upload(&files, &bytes, 5);
        assert_eq!(bytes.load(Ordering::Relaxed), MAX_SESSION_BYTES - 5);
        assert!(reserve_upload(&files, &bytes, 1));
    }

    #[test]
    fn run_id_is_32_lower_hex_characters() {
        let id = run_id();
        assert_eq!(id.len(), 32);
        assert!(id
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    #[test]
    fn exit_cleanup_removes_every_previous_run_folder() {
        let root =
            std::env::temp_dir().join(format!("dropstation-cleanup-test-{}", std::process::id()));
        let first = root.join("first");
        let second = root.join("second");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&first).expect("create first run folder");
        std::fs::create_dir_all(&second).expect("create second run folder");
        std::fs::write(first.join("a.heic"), b"x").expect("write first file");
        std::fs::write(second.join("b.heic"), b"y").expect("write second file");

        assert_eq!(remove_run_dirs(vec![first.clone(), second.clone()]), 2);
        assert!(!first.exists());
        assert!(!second.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
