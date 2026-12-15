# ADR-0011 — Friendly LAN name, open upload-only server

- **Status:** Accepted (2026-12-12)
- **Deciders:** owner, agent
- **Supersedes in part:** ADR-0007 (token requirement), ADR-0003 (token in the QR)

## Context

The Phase 3 server worked and was token-gated, but the URL was still
`http://192.168.2.56:49407/St.Drop/<32 hex>/`. On a phone that means reading an IP, a
five-digit port and a 32-character secret, or scanning the QR. The owner's feedback was
direct: *"Inputting the full https is giant. Want something easy and rememberable like
nottco (my website's name)."*

The owner also clarified the threat model: *"I don't mind anyone on my Wi-Fi, as long as
it doesn't give anyone access to the computer."* That is the key sentence. The asset to
protect is the PC and its files, not the upload slot.

## Decision

1. **Advertise `nottco.local` with mDNS** (`mdns-sd`, service `_http._tcp.local.`,
   instance `Drop Station`). `.local` is the reserved multicast name space, so it does
   not collide with the public `nottco` site.
2. **Prefer port 80** so the URL is exactly `http://nottco.local/`. Fall back to 8080,
   then to an OS-chosen port. The UI always shows the URL that actually works.
3. **Remove the URL token.** The server is open to the LAN by design while the listener
   is on.
4. **Keep the server upload-only.** `GET /` serves the form; `POST /upload` accepts
   files. There is no route that reads, lists, downloads, executes or chooses an output
   path. This is the control that makes an open form acceptable.
5. **Add compensating caps:** HEIC/HEIF name + `ftyp` brand check, 64 MB per file,
   96 MB per request, 20 files per request, **200 files / 2 GB per server run**.
6. **Show the IP URL as a fallback** when it differs from the mDNS URL, because some
   Android versions and browsers do not resolve `.local`.
7. **Withdraw the name on Stop**, together with closing the listener.
8. **Tunnel mode will require a PIN** (Phase 4), because there is no LAN token left to
   rely on once traffic crosses the internet.
9. **Stop after ten idle minutes and delete the run's temp folder on exit**, so neither a
   forgotten listener nor its copies outlive the session. A crash is covered by removing
   folders older than 24 hours at the next start.

## Consequences

**Good**

- The address is short enough to type: `nottco.local`.
- No secret in the URL means nothing leaks through history, screenshots or the QR.
- The remaining attack surface is a write-only, capped upload slot, which matches the
  owner's stated risk tolerance.
- The page and its upload route are independent of host and port, so the same HTML works
  for the name and the IP fallback.

**Bad**

- Any device on the Wi-Fi can upload while the server is on. Spam and disk use are
  bounded by the run caps, by the ten-minute idle stop, and by the user pressing Stop.

- mDNS depends on the network: some routers block multicast, Windows Firewall may block
  UDP 5353, and Android before 12 may not resolve `.local`. The IP fallback is the
  escape hatch.
- Port 80 needs no privilege on Windows but usually does on Linux, so Linux will often
  show `:8080`.
- There is no authentication to reuse for the future tunnel; it needs its own PIN.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Keep the 128-bit token | the owner explicitly asked to remove the typing burden; upload-only already limits the damage |
| Keep the token but put it in a short path | still a long string to type, and the QR was already ignored |
| Short PIN (`nottco.local/1234`) | weak against a LAN attacker and still something to type; adds a false sense of auth |
| Plain `nottco` without `.local` | would resolve to the public website, not the PC |
| Static IP + hosts file | requires per-phone setup, worse than the IP fallback |
| Cloudflare Tunnel for LAN use | crosses the internet, adds accounts and latency for a local transfer |
| Always-on server | unnecessary exposure for a utility that is used in bursts |
