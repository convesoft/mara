---
title: Read JSON values once for all Blood hosts
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
  - mara-kmkkvf
discovered_from: mara-kmkkvf
created_at: 2026-12-28T17:59:35Z
---

Provide a pure Blood reader and streaming interface matching the locked serde_json values and refusals. Use standard library writers only for host envelopes with matching bytes. Leave the engine writer and byte-limited paging to mara-w3a0nv.

Mara items: ADR-PORT-JSON, ADR-PORT-ENGINE, ADR-PORT-MCP, REQ-CLI-MCP-PARITY, REQ-BOUNDED-PAGES, REQ-EXTERNAL-RECORDS-AS-SUPPLIED.

Checks: Compare typed keys, duplicate keys, number range and spelling, Unicode escapes, malformed byte offsets, nesting and consecutive values. Include the 24,697 trial inputs, actual CLI and MCP messages, pure cached tests, native and WebAssembly builds, controls and doubling measurements.
