//! Phone upload over the local network.
//!
//! The desktop app opens one TCP port on every interface, serves a plain HTML
//! page, and accepts `multipart/form-data` posts. A random 16-byte token sits
//! in the URL path, so another device on the same Wi-Fi cannot guess the
//! endpoint. Uploaded files land in a per-run folder under the system temp
//! directory and are then converted by the same core the desktop uses.
//!
//! Nothing here trusts the phone:
//!
//! - only `.heic` / `.heif` names are accepted,
//! - the first bytes must be a real ISO-BMFF `ftyp` box with a HEIF brand,
//! - each file is capped at 64 MB and one request at 96 MB,
//! - at most 20 files are kept per request,
//! - the name goes through [`heic_drop_core::paths::sanitize_stem`] and
//!   [`heic_drop_core::paths::unique_target`].

use axum::{
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use heic_drop_core::paths;
use qrcode::{render::svg, QrCode};
use rand::RngCore;
use serde::Serialize;
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr, TcpListener, UdpSocket},
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

/// Largest single photo accepted, in bytes.
const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;
/// Largest whole request accepted, in bytes. Twenty photos of 4.8 MB fit.
const MAX_REQUEST_BYTES: usize = 96 * 1024 * 1024;
/// Largest number of photos kept from one request.
const MAX_FILES: usize = 20;

/// The phone page, compiled into the binary.
const PHONE_HTML: &str = include_str!("phone.html");

/// What the desktop needs to show the QR code and the address.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanInfo {
    /// Full URL a phone can open, token included.
    pub url: String,
    /// Just the address, so the page can show it without the token.
    pub address: String,
    /// The chosen port.
    pub port: u16,
    /// A complete `<svg>` element, ready to insert into the page.
    pub qr_svg: String,
}

/// One running server. Dropping the sender asks the axum task to stop.
struct Server {
    info: LanInfo,
    shutdown: oneshot::Sender<()>,
}

/// Tauri-managed state: either one server or none.
#[derive(Default)]
pub struct LanState {
    server: Mutex<Option<Server>>,
}

/// Everything an upload handler needs, shared across requests.
struct UploadCtx {
    app: AppHandle,
    token: String,
    dir: PathBuf,
    /// Names already handed out in this run, lowercase.
    used: Mutex<HashSet<String>>,
}

/// Start the phone server, or return the running one.
///
/// Binds an ephemeral port on `0.0.0.0`, so the phone can reach the desktop
/// from the same network. The first start may trigger a Windows Firewall
/// prompt: that prompt is for this listener.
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

    let token = random_token();
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
        .map_err(|error| format!("could not open a port: {error}"))?;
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
    let url = format!("http://{ip}:{port}/u/{token}/");
    let qr_svg = qr_svg(&url)?;

    // One folder per server run. The token changes every run, so old uploads
    // are never mixed into a new batch.
    let dir = std::env::temp_dir()
        .join("dropstation-uploads")
        .join(&token);
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("could not create the upload folder: {error}"))?;

    let ctx = Arc::new(UploadCtx {
        app: app.clone(),
        token: token.clone(),
        dir,
        used: Mutex::new(HashSet::new()),
    });

    let router = Router::new()
        .route("/", get(root_page))
        .route("/u/{token}", get(phone_page))
        .route("/u/{token}/", get(phone_page))
        .route("/u/{token}/upload", post(upload))
        .with_state(ctx)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES));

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

    let info = LanInfo {
        url,
        address: ip.to_string(),
        port,
        qr_svg,
    };
    println!("Drop Station phone server listening on port {port}");

    let mut guard = state.server.lock().map_err(|_| "phone state is poisoned")?;
    *guard = Some(Server {
        info: info.clone(),
        shutdown: shutdown_tx,
    });
    Ok(info)
}

/// Stop the phone server. Safe to call when it is already stopped.
#[tauri::command]
pub fn lan_stop(state: tauri::State<'_, LanState>) -> Result<(), String> {
    let mut guard = state.server.lock().map_err(|_| "phone state is poisoned")?;
    if let Some(server) = guard.take() {
        let _ = server.shutdown.send(());
    }
    Ok(())
}

/// A tiny explanatory page for anyone who opens the bare address.
async fn root_page() -> Html<&'static str> {
    Html(
        "<!doctype html><meta charset=\"utf-8\"><title>Drop Station</title>\
         <p style=\"font:16px system-ui;padding:24px\">Open the link shown in \
         Drop Station on the desktop.</p>",
    )
}

/// The phone page. It reads the token from its own path.
async fn phone_page() -> Html<&'static str> {
    Html(PHONE_HTML)
}

/// Receive one multipart request of photos.
async fn upload(
    State(ctx): State<Arc<UploadCtx>>,
    Path(token): Path<String>,
    mut multipart: Multipart,
) -> Response {
    if token != ctx.token {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }

    let mut saved: Vec<PathBuf> = Vec::new();
    let mut skipped = 0usize;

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

        match save_upload(&ctx, &name, &bytes).await {
            Ok(path) => saved.push(path),
            Err(_) => skipped += 1,
        }
    }

    if saved.is_empty() {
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

/// 16 random bytes as 32 lowercase hex characters.
fn random_token() -> String {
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

/// Render the URL as a standalone SVG.
fn qr_svg(text: &str) -> Result<String, String> {
    let code = QrCode::new(text.as_bytes())
        .map_err(|error| format!("could not build the QR code: {error}"))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(128, 128)
        .quiet_zone(true)
        .build())
}
