---
title: Match the CLI grammar and operation descriptions
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
closed_at: 2026-12-28T20:48:20Z
---

Port the operation registry, option and positional parsing, help, formatting choices, errors and exit decisions. Share typed inputs with the MCP and daemon adapters. Reuse Blood CLI examples only for behaviors they preserve.

Mara items: REQ-CLI-MCP-PARITY, ADR-GROUP-VERB-COMMANDS, ADR-NO-REDERIVATION-IN-CLI, ADR-PORT-PARITY.

Check in disposable projects. Compare the full operation list with Rust, every help page, aliases, defaults, repeats, required options, invalid bytes and argument order. Test command parsing as values and through the executable. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Read argv bytes before decoding. A byte ff in an argument must cause exit 2 with invalid-argument. std.os.args() silently replaced it in the trial.

**Result** The Blood executable reads command lines from their bytes, prints the usage and refuses malformed arguments as Rust does. One table describes its 31 operations for the CLI, the MCP tools and the daemon. `project convert` stays in Rust (ADR-PORT-CONVERSION): the port lists it nowhere and refuses it without a write in a project that Rust converts. An operation that is not ported yet is refused by name with `unavailable-operation` and exit 2.

**Proof** In a disposable copy on base 36fe36e5:

- `dev verify blood-cli`: 0 differences in 8,043 command lines (6,063 refused, 1,980 accepted) and 3,470 tool calls (2,935 refused, 535 accepted). It also compares the usage, the tools with and without `--project`, bytes that are no UTF-8, and `project convert`.
- `scripts/blood --json test`: 37 of 37 ran on an empty store and all 37 were cached on the second run. 22 are in `mara.cli`.
- `dev blood check`: exit 0, with two advice notes on ignored write errors, which match Rust.
- `dev verify blood`: 99 of 99. The four new test files must stay cached.
- `dev checks`: 1,110 nextest and 220 Vitest cases, format, lint, types and assumptions passed.

**Controls** Without the check for a `+` in a cursor's offset, the comparison found 28 differences and exited 1, and the Blood test of cursors failed (36 of 37). With the port in place of Rust it exited 2, because no `project convert` was listed. Each run also changes one description in a second copy and must find it.

**Rust tests** Each of the six rows of `reference/blood-checks/wire.tsv` was compared with its Rust test. Every input and expected text is asserted in Blood. The one difference is `project convert`, which the Blood usage test requires to be absent.

**Left to the operations** 28 command lines are accepted here and refused by Rust in the operation itself: positional paths, IDs, language names, `--repository` with `--version`, fields both set and cleared, and `--allow-project`. The issues that port those operations own these checks, the `--debug-stats` line and diagnostics in failures. The tool functions stay private until the MCP server calls them, because `unwired_export` refuses a public function without a caller.

**Rejected** `std.os.args()`, which replaces bytes that are no UTF-8. `std.json` for messages, which writes a backspace and a form feed differently from Rust. A second copy of the workspace helpers in `blood-cli.mjs`.
