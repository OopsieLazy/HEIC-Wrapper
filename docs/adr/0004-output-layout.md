# ADR-0004 — Output layout: `Desktop\HEIC Converted\<timestamp>\`

- **Status:** Accepted (2026-12-10)
- **Deciders:** owner

## Context

Converted files must be easy to find and must never land inside the converter's source
folder. The owner asked for a folder on the Desktop, with a name they choose, and one
group per batch.

## Decision

- Root: `<Desktop>\HEIC Converted\`
- Each drop or phone session: a subfolder named `YYYY-MM-DD_HHMM` in local time.
- Collision on the same minute: append `-2`, `-3`, …
- Subfolders from a dropped directory are mirrored inside the batch folder.
- Originals are never modified or deleted.

Example:

```
Desktop\HEIC Converted\2026-12-10_1432\
├─ IMG_3136.jpg
└─ trip\IMG_4001.jpg
```

## Consequences

**Good**

- One predictable place; no hunting through the project folder.
- Batches never mix.
- Timestamp sort matches when the work happened.

**Bad**

- A user who wants everything flat must move files afterwards (we may add a "flat"
  toggle later).
- Timestamps are local time, so a DST change can duplicate a name; the `-2` suffix
  handles it.

## Alternatives rejected

| Option | Why rejected |
| --- | --- |
| Inside the repo (`./converted`) | pollutes source, easy to commit by accident |
| Next to the source folder | scatters output across the disk |
| One flat folder | mixes batches, hard to find a session |
