# ADR-0003 — Phone transfer: local HTTP page, not a hosted website

- **Status:** Accepted (2026-12-10); address and token amended by
  [ADR-0011](0011-friendly-lan-name.md)
- **Deciders:** owner, agent

## Context

The owner asked whether the PC app could run "a webserver through my website, which is
on Cloudflare and hosted by GitHub Pages."

Facts:

- **GitHub Pages serves static files only.** It cannot run conversion code, hold a
  connection to the PC, or accept an upload.
- Cloudflare's edge cannot reach a home PC unless a tunnel (`cloudflared`) runs on that
  PC.
- Uploading photos to a third-party service contradicts the privacy goal.
- A native phone app is 10× the work for the same outcome.

## Decision

The **PC hosts a small HTTP server** while the user is receiving. The phone opens a
one-page upload form over the **local network**. A QR code carries the address and a
per-session token.

The static website is **not** in the runtime path. An optional Cloudflare Tunnel is a
later, explicit, off-by-default feature (Phase 4) for use outside the LAN.

## Consequences

**Good**

- No cloud, no account, no third-party upload; works offline.
- Zero install on the phone.
- Same conversion pipeline as the desktop drop.
- Fast on LAN; limited only by Wi-Fi.

**Bad**

- Only works when the PC app is running and both devices are on the same network
  (unless the tunnel is enabled).
- The phone page is a small web surface we must secure (see ADR-0007).
- Firewalls can block the port; needs a clear first-run hint.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| GitHub Pages / static host | cannot run code or receive files |
| Cloudflare Worker + R2 | uploads photos to a third party; adds accounts and cost |
| Native iOS/Android app | large extra scope; store review; two more codebases |
| USB cable | works, but not "from the phone in my hand" |
