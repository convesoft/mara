---
title: Choose the HTTP request reader for the Blood daemon
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
discovered_from: mara-9dg99c
created_at: 2026-12-28T18:30:16Z
---

Decide how the optional Blood listener will read the same request line and headers as Rust. A difference in parsing can change what reaches the origin and session checks. The listener remains a separate implementation in mara-9dg99c.

Mara items: ADR-HTTPARSE-LISTENER, ADR-HTTP-BY-FLAG, REQ-BROWSER-ACCESS-AUTHORIZED, ADR-PORT-TOOLS, ADR-PORT-HTTP-HEAD.

- [ ] Which reader can replace httparse for Blood without changing accepted requests, refusals or byte limits?

Check the pinned Rust reader and the comparison of in-memory fragments. Preserve the size, header count and time limits. Record how to repeat the comparison against the implementation. Keep the order and scope of authorization unchanged. Run dev checks and both revision comparisons on disposable copies.
