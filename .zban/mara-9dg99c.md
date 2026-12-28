---
title: Serve the authorized loopback browser transport
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-chx5sq
  - mara-4d9sj2
created_at: 2026-12-28T16:35:09Z
---

Support the optional listener with the same base path restrictions, origin, bearer credential, Host, HTTP/1.1 framing, body limit, timeout, headers and response rules as Rust. Keep parsing at a reviewed boundary.

Mara items: ADR-HTTP-BY-FLAG, ADR-HTTPARSE-LISTENER, ADR-PORT-HTTP-HEAD, REQ-BROWSER-ACCESS-AUTHORIZED, ADR-PORT-TOOLS.

Check in disposable projects. Exercise the real browser and daemon listener suites in disposable projects. Compare allowed and refused requests, framing and order of refusal, and verify other clients still work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Read the request head as bytes with the logic of httparse 1.10.1 and retain its license notice. Compare every field, the exact refusal or close, the read at which Mara decides and the unread bytes against the pinned reader. Check each way of splitting a request across reads, the 64 KiB and 64 header boundaries and the CPU work when the head comes in small fragments. Keep the 10 second socket timeouts and all existing authorization tests.
