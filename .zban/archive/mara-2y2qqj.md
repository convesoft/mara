---
title: Decide whether the port's MCP server answers a burst in the order of its lines
status: done
type: task
tags:
  - blood
  - maintainer
parent: mara-2h3wx1
discovered_from: mara-ypzcp8
created_at: 2026-12-29T11:34:00Z
closed_at: 2026-12-29T11:59:48Z
---

A client can send several messages to `mara mcp` at once. Where these include a broken message or the same ID twice, the Rust server and the Blood server answer differently. A client that sends valid messages with different IDs sees no difference in content.

| Input in one write, after `initialize` | Rust (10 of 10 runs) | Blood (10 of 10 runs) |
| --- | --- | --- |
| `ping` 1, `{}`, `ping` 2 | error -32600, answer 1, answer 2 | answer 1, error -32600, answer 2 |
| `ping` 1, `ping` 1, `ping` 2 | answer 1, answer 2 | answer 1, answer 1, answer 2 |

Rust's order comes from its library rmcp 3.10.0. It writes the error while it reads, before the tasks of earlier requests ran. It also keeps running calls by their ID alone, so the second call with an ID replaces the first and one answer is lost. JSON-RPC promises no order and forbids a client to reuse an ID that is still running.

ADR-PORT-MCP keeps the order of the responses, and ADR-PORT-TOOLS leaves any exception other than the wording of messages to the maintainer.

**Recommendation:** approve the behavior of Blood. Each line gets its answer, in the order of the lines, and none is lost. A copy of Rust's behavior would have to drop an answer on purpose.

- [x] The maintainer approves the order of Blood, or asks for that of Rust.
- [x] Record the decision under ADR-PORT-REFERENCE-DEFECTS or ADR-PORT-MCP, and make `dev verify mcp` compare accordingly.

## Summary of Changes

The maintainer approved the behavior of Blood on 2026-12-29. ADR-PORT-MCP records it. `dev verify mcp` compares both servers without the order of such errors, and has a new case that requires the order of the lines from both Blood programs.
