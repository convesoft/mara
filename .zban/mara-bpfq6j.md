---
title: Run every local command with the Blood engine
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-p49ytm
  - mara-p0w5qd
  - mara-7rbtxb
  - mara-jpg7cn
  - mara-jnm5dj
  - mara-rx15fk
  - mara-5k4t86
created_at: 2026-12-28T16:35:09Z
---

Join the typed CLI registry with the native session and writer for every command in direct mode. Preserve output streams, status codes, project selection, rendered bytes, diagnostic ordering and per-request counters. Include the same hooks only in the test build.

Mara items: REQ-CLI-MCP-PARITY, REQ-OUTPUT-FILE, REQ-READS-NEVER-WRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, ADR-PORT-CHECKS, ADR-PORT-HOOKS.

Check in disposable projects. Drive all direct CLI suites with MARA_BIN, rerun dev verify cli against the release build and check every version, help, refusal, output and file effect against the Rust pin and later changes. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

ADR-PORT-CONVERSION leaves project convert exclusively in Rust. Keep legacy project detection, refusal without changes and accurate guidance to the Rust command. Do not expose a Blood conversion command, tool or API, or call Rust from Blood. Run the shared assertions and record conversion evidence separately under mara-7j7vjx.

Left by mara-p49ytm: print the line of `--debug-stats` on standard error, with zero counters after a usage text or a refused command line too, as `mara --help --debug-stats --format=json` does in Rust. Give failures their diagnostics. Refuse inside the operation the 28 compared command lines that the grammar accepts, and also invalid positional paths, invalid language names, and a field both set and cleared, which no generated case holds yet.
