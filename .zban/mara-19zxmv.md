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
  - mara-dme363
  - mara-dtdxsb
created_at: 2026-12-28T16:34:11Z
---

Integrate the verified C client for code add and update only. Preserve root and hostname checks, proxy and NO_PROXY patterns, redirects, URLs, limits including DNS timing, cache placement, user repository decisions and checksums.

Mara items: ADR-PORT-DOWNLOADS, ADR-UREQ-RUSTLS-FETCH, ADR-PORT-LIBRARIES, ADR-GRAMMAR-TRUST-ON-FIRST-USE, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-UPDATE-OUTDATED-PINS.

Check in disposable projects. Compare real Rust and TypeScript downloads, loopback certificates, truncation, Unicode, proxy wildcard, bad pin, expired trust and refusal cases. Confirm unchanged cache and project after every failure. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-FETCH. Include the precise NO_PROXY semantics, the start of the connection budget after DNS resolution, and non-ASCII URI cases.

Exercise a missing TLS close on an HTTPS body with no declared length, conflicting redirect targets and an immediate pause after the Location line over loopback. Keep the redirect successful when the next complete header arrives before the pause. Check an ordinary successful retry after each refusal, first use and an existing cache, byte preservation, module validation, durable staging, deadlines, size and pin checks. Keep all three cases under ADR-PORT-DOWNLOADS.

Also refuse an HTTP 200 response with conflicting Location fields as approved in mara-dtdxsb. Preserve success on equal values, with no second request. Check both grammar and query using first-use, populated and damaged caches. Require unchanged bytes and metadata on refusal and successful ordinary retries. No other changes are approved.

## Pins (from mara-4q8znw)

Check downloaded bytes with `GrammarPin.check` and `TestsPin.check` of `blood/engine/config.blood`, or compute the pin of a first use with `grammar_checksum` and `Digest.of_bytes` of `blood/engine/digest.blood`, before a file is written to the cache or the project. `Digest.checksum` spells the pin and `Digest.from_checksum` reads one.
