# 06 — Security and privacy

The app handles **personal photos** and runs a **network listener**. That combination
deserves a written threat model, even for a personal tool.

## What we are protecting

| Asset | Why it matters |
| --- | --- |
| Photos | private; may contain people, locations, metadata |
| The PC | the app runs with the user's file permissions |
| The local network | other devices must not be able to browse the PC |
| The output folder | must not be writable by a stranger on the LAN |

## Threat model

| # | Threat | Impact | Mitigation |
| --- | --- | --- | --- |
| T1 | Anyone on the Wi-Fi finds the port and uploads junk | disk fill, nuisance | random 128-bit token in the URL; server only runs while receiving; auto-stop |
| T2 | Stranger downloads files via the server | data leak | server has **no read/download route**; it only accepts uploads |
| T3 | Path traversal in a filename (`../../evil`) | overwrite system files | sanitise names, strip separators, reject absolute paths, confine to batch dir |
| T4 | Pixel bomb / decompression bomb | RAM exhaustion, crash | max pixels + max memory in the decoder; max file size |
| T5 | Malicious HEIC exploits the decoder | code execution | pure-Rust decoder, `#![forbid(unsafe_code)]`, size limits, keep dependency updated |
| T6 | Tunnel exposes the app to the internet | public attack surface | off by default, PIN required, token rotation, Cloudflare caps, user can stop it |
| T7 | Token leaks via shoulder-surfing the QR | unauthorised upload | token is per-session and expires; stop button invalidates it |
| T8 | Malware reads the output folder | data leak | out of scope for this app; use OS file permissions / disk encryption |
| T9 | Supply-chain crate compromise | code execution | minimal dependencies, `cargo audit`, pinned lockfile, review new crates |
| T10 | Secrets committed to git | leak | `.gitignore`, no secrets in code, audit before every commit |

## Server rules (non-negotiable)

1. Bind only while the user has the receiver **on**.
2. Require the session token on every request; wrong token → `404`.
3. Only accept `POST` to the upload route. No directory listing, no file download.
4. Reject uploads above the configured size/count/pixel limits.
5. Rotate the token each session; invalidate on stop.
6. Auto-stop after the configured idle period.
7. Never log file contents, tokens, or GPS. Log counts and errors only.
8. If tunnel mode is on, require a PIN in addition to the token.

## What we deliberately do not build

- No account system, no cloud sync, no analytics, no telemetry.
- No "open this port permanently" option.
- No remote shell or file browser.
- No auto-update that downloads and runs code without consent.

## Phone page hardening

- No inline third-party scripts; the page is self-contained.
- `Content-Security-Policy` limited to self.
- No `eval`, no remote fonts.
- Upload progress only; no preview of other users' files.
- The page is served only from the PC, so it dies when the app closes.

## Tunnel guidance (Phase 4)

- `cloudflared` is a **separate** program the user installs and runs.
- The app prints the exact command; it does not run it silently.
- Prefer a named tunnel with an access policy over a quick `trycloudflare.com` URL.
- Document that Cloudflare sees traffic metadata, even though it is TLS-terminated at
  the edge.
- Recommend turning the tunnel off when not travelling.

## Privacy statement (for the README)

> HEIC Drop converts photos on your own computer. It does not upload them to any
> service. The phone page is served by your PC over your local network. The only
> exception is if you explicitly enable the optional Cloudflare Tunnel.

## Audit checks (run every pass)

- [ ] No `0.0.0.0` bind without token.
- [ ] No second route that returns file bytes.
- [ ] Filename sanitising has tests for `..`, absolute paths, reserved Windows names.
- [ ] Size and pixel limits enforced **before** decode.
- [ ] `cargo audit` clean, or exceptions documented.
- [ ] No secret, token, or personal path in git.
