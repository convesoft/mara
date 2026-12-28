---
title: Download pinned grammar files with Rust's trust and network behavior
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-4q8znw
  - mara-ms0djk
  - mara-f6r7jf
created_at: 2026-12-28T16:34:11Z
---

Integrate the verified C client for code add and update only. Preserve root and hostname checks, proxy and NO_PROXY patterns, redirects, URLs, limits including DNS timing, cache placement, user repository decisions and checksums.

Mara items: ADR-UREQ-RUSTLS-FETCH, ADR-PORT-LIBRARIES, ADR-GRAMMAR-TRUST-ON-FIRST-USE, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-UPDATE-OUTDATED-PINS.

Check in disposable projects. Compare real Rust and TypeScript downloads, loopback certificates, truncation, Unicode, proxy wildcard, bad pin, expired trust and refusal cases. Confirm unchanged cache and project after every failure. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-FETCH. Include the precise NO_PROXY semantics, the start of the connection budget after DNS resolution, and non-ASCII URI cases.
