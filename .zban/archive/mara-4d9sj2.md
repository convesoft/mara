---
title: Choose the HTTP request reader for the Blood daemon
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
discovered_from: mara-9dg99c
created_at: 2026-12-28T18:30:16Z
closed_at: 2026-12-28T18:38:51Z
---

Decide how the optional Blood listener will read the same request line and headers as Rust. A difference in parsing can change what reaches the origin and session checks. The listener remains a separate implementation in mara-9dg99c.

Mara items: ADR-HTTPARSE-LISTENER, ADR-HTTP-BY-FLAG, REQ-BROWSER-ACCESS-AUTHORIZED, ADR-PORT-TOOLS, ADR-PORT-HTTP-HEAD.

- [x] Which reader can replace httparse for Blood without changing accepted requests, refusals or byte limits? Use the pure reader of [ADR-PORT-HTTP-HEAD](../../docs/daemon.mara.md#01MAYYPFHQWBGWX8CY11MWR072).

Check the pinned Rust reader and the comparison of in-memory fragments. Preserve the size, header count and time limits. Record how to repeat the comparison against the implementation. Keep the order and scope of authorization unchanged. Run dev checks and both revision comparisons on disposable copies.

**Proof** On Linux x64 the Blood 0.0.25 reader matched the pinned `read_head` and `Head::of` over 39,882 inputs. `cmp` found identical records including consumed bytes, boundaries, refusals and bodies. Six controls passed. `pkg/http` alone disagreed on 11,743 of these inputs. It cannot replace this reader. The socket deadline and actual connections remain with mara-9dg99c.

In a disposable copy `dev checks` passed 1,110 nextest and 220 Vitest cases, the schema, project and tracker checks. Both revision comparisons were complete with all 1,282 tests. The enforcement map had 204 rows and no gaps. The installed Rust executable remains in use.
