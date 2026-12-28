---
title: Match the CLI grammar and operation descriptions
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
---

Port the operation registry, option and positional parsing, help, formatting choices, errors and exit decisions. Share typed inputs with the MCP and daemon adapters. Reuse Blood CLI examples only for behaviors they preserve.

Mara items: REQ-CLI-MCP-PARITY, ADR-GROUP-VERB-COMMANDS, ADR-NO-REDERIVATION-IN-CLI, ADR-PORT-PARITY.

Check in disposable projects. Compare the full operation list with Rust, every help page, aliases, defaults, repeats, required options, invalid bytes and argument order. Test command parsing as values and through the executable. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Read argv bytes before decoding. A byte ff in an argument must cause exit 2 with invalid-argument. std.os.args() silently replaced it in the trial.
