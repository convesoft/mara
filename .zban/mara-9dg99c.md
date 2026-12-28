---
title: Serve the authorized loopback browser transport
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-chx5sq
created_at: 2026-12-28T16:35:09Z
---

Support the optional listener with the same base path restrictions, origin, bearer credential, Host, HTTP/1.1 framing, body limit, timeout, headers and response rules as Rust. Keep parsing at a reviewed boundary.

Mara items: ADR-HTTP-BY-FLAG, ADR-HTTPARSE-LISTENER, REQ-BROWSER-ACCESS-AUTHORIZED, ADR-PORT-TOOLS.

Check in disposable projects. Exercise the real browser and daemon listener suites in disposable projects. Compare allowed and refused requests, framing and order of refusal, and verify other clients still work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
