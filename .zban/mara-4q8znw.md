---
title: Compute Mara’s digests with Blood’s built-in BLAKE3
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:34:11Z
---

Reproduce exactly the Rust input streams, chunk boundaries, domains, checksum spelling and fixed sizes for content, revisions, generations, cursor keys and grammar pins. Use Blood 0.0.25’s built-in std.hash.Blake3 in the pure engine, as approved in ADR-PORT-LIBRARIES. Keep the existing algorithm and every pin check.

Mara items: ADR-PORT-LIBRARIES, ADR-SCAN-HASH, REQ-SCAN-HASH, REQ-STABLE-IDENTITY.

Check in disposable projects. Compare the official vectors, every hash fixture and real pins, lengths around chunk boundaries, changed queries and wrong inputs. Prove refusal before use or write. Compare one-shot and streaming digests across native and WebAssembly targets. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
