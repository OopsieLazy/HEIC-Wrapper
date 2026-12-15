# ADR-0007 — Security model: token-scoped, upload-only, on-demand

- **Status:** Superseded in part by [ADR-0011](0011-friendly-lan-name.md) (2026-12-12);
  the token requirement is replaced by an open, upload-only server with run caps
- **Originally:** Accepted (2026-12-10)
- **Deciders:** owner, agent

## Context

The phone feature opens a network port on the PC. The asset is personal photos. The
server must be safe on a home Wi-Fi and defensible if a tunnel is enabled.

## Decision

The server:

1. Runs **only while the user is receiving**; stopped manually or after an idle timeout.
2. Requires a **128-bit random token** in the URL for every request.
3. Is **upload-only** — there is no route that returns file bytes, and no directory
   listing.
4. Enforces **limits before decode**: max files per batch, max bytes per file, max total
   bytes, max pixels, max memory.
5. **Sanitises filenames** and confines all writes to the batch directory. Rejects
   absolute paths and `..`.
6. Rotates the token every session and invalidates it on stop.
7. In **tunnel mode**, additionally requires a PIN.
8. Logs counts and errors only — never tokens, contents, or GPS.

## Consequences

**Good**

- The attack surface exists only while the user intends it.
- A stranger who finds the port still cannot use it without the token.
- Even with the token, they cannot read the PC's files.
- Resource limits stop trivial denial-of-service.

**Bad**

- More code to test.
- A token in a URL can leak via history or screenshots; the session is short-lived and
  the page sets `Referrer-Policy: no-referrer`.
- A determined attacker on the LAN could still flood uploads while the receiver is on;
  rate limiting is a Phase 4 hardening item.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| No auth on LAN | any device could fill the disk |
| Basic auth only | weaker than a random token; credentials get reused |
| Always-on server | unnecessary exposure for a utility |
| mTLS like LocalSend | strong, but heavy for a one-page upload form |
