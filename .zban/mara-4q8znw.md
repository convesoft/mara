---
title: Compute Mara's digests through the official C interface
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
  - mara-f6r7jf
created_at: 2026-12-28T16:34:11Z
---

Reproduce exactly the Rust input streams, chunk boundaries, domains, checksum spelling and fixed sizes for content, revisions, generations, cursor keys and grammar pins. Isolate real C calls in the host. Require independent audit evidence before acceptance, tracked separately.

Mara items: ADR-PORT-LIBRARIES, ADR-SCAN-HASH, REQ-SCAN-HASH, REQ-STABLE-IDENTITY.

Check in disposable projects. Compare the official vectors, every hash fixture and real pins, lengths around chunk boundaries, changed queries and wrong inputs. Prove refusal before use or write. Do not waive audit or change an algorithm. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
