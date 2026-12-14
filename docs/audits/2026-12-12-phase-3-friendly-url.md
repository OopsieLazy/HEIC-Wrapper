# Phase 3 audit addendum — friendly LAN name and open uploads

- **Date:** 2026-12-12
- **Reviewer:** agent, wearing the senior-engineer hat
- **Scope:** the change from a token URL on an ephemeral port to `http://nottco.local/`
  over mDNS; `app/src-tauri/src/lan.rs`, `app/src-tauri/src/phone.html`,
  `app/src/main.js`, the new `mdns-sd` dependency, and the docs touched by the change.
- **Related:** [Phase 3 audit](2026-12-12-phase-3-lan.md), [ADR-0011](../adr/0011-friendly-lan-name.md),
  [PR 0005](../pr/0005-friendly-phone-url.md).
- **Method:** build and run the real app, open the sheet, copy the URL from the
  clipboard, resolve the name, read the page over both the name and the IP, upload a real
  HEIC, probe read routes, press Stop, restart, and compare each claim with an
  observation. Nothing below is inferred from the diff alone.

## Verdict

**Accepted for the owner's stated threat model.** The owner explicitly accepts uploads
from any device on the Wi-Fi and asked for a short, memorable address. The server remains
upload-only — it cannot read, list, download, execute, or choose an output path — and the
new run caps bound disk and CPU use. The removal of the token is a deliberate reduction in
access control, not an accident, and is recorded in ADR-0011.

The exit criterion for Phase 3 (real iPhone and Android uploads) is **still open**. This
addendum only covers the address and access change.

## Evidence

| Check | Result |
| --- | --- |
| Sheet URL | `http://nottco.local/`, no port, IP fallback underneath |
| `Resolve-DnsName nottco.local` | `A 192.168.2.56` |
| `GET http://nottco.local/` | `200`, 4627 bytes |
| `GET http://192.168.2.56/` | `200`, same page |
| `GET /upload` | `405` (no read route) |
| `GET /secret`, `GET /C:/Windows/win.ini` | `404` |
| Real upload `IMG_3139.HEIC` | `200`, `1 saved`, converted to a 3.9 MB JPEG |
| Stop, then name | no longer resolves (`curl` exit 6) |
| Stop, then IP | connection refused (`curl` exit 7) |
| Restart | name resolves and page answers `200` again |

Port 80 was free on this machine, so the URL had no port. The 8080 and ephemeral paths are
code paths, not observed on this host.

## Findings

### B1 — Open uploads are a deliberate trade (accepted, with caps)

There is no token. Any device on the LAN can open the form and post files while the
listener is on. The owner accepted this exposure explicitly. The controls that make it
survivable:

- upload-only routes (`GET /`, `POST /upload`);
- HEIC/HEIF name and `ftyp` brand checks;
- 64 MB per file, 96 MB per request, 20 files per request;
- 200 files / 2 GB per server run, then `429`;
- the listener exists only while the user has it on, and `Stop` closes it.

Residual risk: spam, disk use, and CPU use until the run cap or Stop. Rate limiting and
idle auto-stop remain open (A1). A stranger still cannot read the PC.

### B2 — mDNS is unauthenticated (medium, accepted)

Any device on the LAN can answer for `nottco.local`. A hostile device that wins the race
could receive photos intended for the PC. This is inherent to mDNS; `.local` has no
certificate. The practical exposure is a local attacker who is already on the Wi-Fi.

Possible hardening, if it ever matters: show the IP URL first and the name second, or
advertise a random per-run name. Both cost the exact convenience the owner asked for. For
now this is accepted and documented, not hidden.

### B3 — Port 80 can be taken (low, handled)

If another service owns 80, the code tries 8080, then an OS-chosen port. The sheet shows
the URL that actually works, so the user never sees a URL with the wrong port. On Linux a
non-root process usually cannot bind 80, which lands on 8080.

### B4 — mDNS failure is silent but not fatal (info)

If `ServiceDaemon::new`, `ServiceInfo::new`, or `register` fails, `advertise` returns
`None` and the URL becomes the IP URL. Uploads still work. The sheet shows the IP as the
main link in that case, so the user is not given a name that cannot resolve. There is no
separate warning that mDNS is unavailable; the URL itself is the signal.

### B5 - Firewall needs both TCP and UDP 5353 (low, open)

The first start may prompt for the TCP port and for multicast DNS. If UDP 5353 is blocked,
the name will not resolve even though uploads over the IP work. The app still has no
first-run firewall hint (A4). Test on a clean Windows profile.

Observed on the dev machine (2026-12-13): an earlier dismissed prompt had left two explicit
**Block** rules named `Drop Station` for `heic-drop-app.exe`, one for TCP and one for UDP,
Private profile. The PC could reach `http://nottco.local/` but the phone could not connect
at all. Deleting those rules and adding program-scoped **Allow** rules for TCP and UDP 5353
cleared it. This is the failure mode A4 should explain in the UI: a Block rule beats an
Allow rule, so the fix is to remove the block, not just add a permit.

### B6 — New dependency: `mdns-sd` (reviewed)

`mdns-sd 0.22.1`, Apache-2.0 OR MIT, pure Rust, four transitive crates (`flume`,
`if-addrs`, `socket-pktinfo`, plus the crate itself). Default features are off, so the
async/logging integrations are not compiled. It runs its own responder thread, which is
stopped explicitly in `lan_stop`. `cargo audit` reports no vulnerabilities in the
committed lockfile; it does list one **allowed** warning: `chrono` is unmaintained, pulled
in transitively by Tauri (`tauri-utils` → `serde_with`). That is not new in this change and
is recorded rather than hidden.

### B7 — Session caps are process-local (info)

`files` and `bytes` are atomics on the current `UploadCtx`. Stop and start resets them.
That is the intent: the cap is per run, not per day. A user who needs more can restart.

### B8 — A1 and A3 remain open (unchanged)

Idle auto-stop is still missing (A1), and temp upload folders are still not deleted
automatically (A3). The run cap reduces the disk consequence of a forgotten listener but
does not replace the timeout. Both stay on the roadmap.

### B9 — The old token code is gone (verified)

There is no `token` field in `UploadCtx`, no `random_token`, and no token route. The only
secrets left are none. `run_id()` remains, but only names the temp folder and is never
shown to the client.

## What was done well

- The page URL is built from `host` and `port` once; the fallback is a separate value, so
  the UI cannot show a URL that the server is not listening on.
- The page derives `/upload` from its own path, so the name and the IP URL share one code
  path.
- mDNS failure degrades to the IP instead of failing the start.
- Stop withdraws the mDNS record together with the listener; a stale name is not left on
  the network.
- The session cap is checked before the write, and the counters are only advanced after a
  successful save.

## Security sign-off block

```
Security audit - 2026-12-12 (Phase 3 friendly URL addendum)
Secrets:      no token or key remains; manual scan clean; gitleaks still unavailable locally
Dependencies: mdns-sd 0.22.1 (Apache-2.0 OR MIT, default features off); cargo audit clean
Injection:    no shell; fixed routes; page uses textContent; paths sanitised
Auth:         no token by design (ADR-0011); server is upload-only, 200 files / 2 GB per run
DoS:          64 MB/file, 96 MB/request, 20 files/request, 200 files/2 GB/run; decoder limits unchanged
Privacy:      no telemetry; logs print the port only; mDNS name is public on the LAN
Threat model: docs/06-security.md updated; T1/T2/T7 reflect the open-upload model
Blocking findings: A2 (real-phone test) unchanged; B2 accepted by the owner's threat model
```
