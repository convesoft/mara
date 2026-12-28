---
title: Run the same operations through MCP and the daemon
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bpfq6j
  - mara-chx5sq
  - mara-9dg99c
  - mara-ypzcp8
  - mara-31djh2
created_at: 2026-12-28T16:35:09Z
---

Connect single-process operation dispatch, interactive MCP, the Unix client/server and browser listener to the same Blood session. Keep the same error conversion, cancellation, writer serialization, idle and recovery rules.

Mara items: REQ-CLI-MCP-PARITY, REQ-FIRST-CALL-IN-PROCESS, REQ-READS-DURING-VALIDATION, REQ-BROWSER-ACCESS-AUTHORIZED, ADR-PORT-HOOKS.

Check in disposable projects. Run the complete MCP and daemon suites plus comparison cases for old and current clients, simultaneous reads during validation, killed writers, cache reuse, shutdown and protocol recovery. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Compare every served flag with the pinned registry. Independently check the full operation set before comparing direct and daemon calls, since daemon/parity.rs selects the tools to send with a Rust predicate.

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Keep legacy project detection, refusal without changes and accurate guidance to the Rust command. Do not expose a Blood conversion command, tool or API, or call Rust from Blood. Run the shared assertions and record conversion evidence separately under mara-7j7vjx.
