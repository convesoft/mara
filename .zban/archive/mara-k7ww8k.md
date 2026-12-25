---
title: Share the CLI and MCP parity cases of the daemon and MCP suites
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:17:09Z
closed_at: 2026-12-25T19:23:32Z
---

## Goal

The `daemon` and `mcp` suites of `mara` take the cases that compare the CLI with MCP from one shared file, and test exactly what they tested before.

Mara items: ADR-TEST-SUPPORT-MODULES, REQ-CLI-MCP-PARITY, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-PROGRAM-FAULTS-REPORTED. No item changes.

## Context

Audit unit `X06`, findings `clones-02/f2`, `mara-tests-21/f1`, `mara-tests-21/f10` and `mara-tests-21/f12`. `daemon/parity.rs` and `mcp/parity.rs` each hold a copy of the gate program, the query entries, the arguments of `query gate passed` and the comparison of files.

- [x] `support/parity.rs` holds the comparison of files, the gate program, the query entries and the gate arguments
- [x] Both suites use it, and no copy is left
- [x] `support/requests.rs` keeps only `Usage`, `usage` and `mcp_request`
- [x] Each suite runs the same tests and cases as before
- [x] A changed shared case fails a named test in each suite

## Summary of Changes

`crates/mara/tests/support/parity.rs` holds what the two suites share. `files`, `pair_mids` and `tool_result` moved there from `requests.rs` unchanged. No Mara item changes, and no `@mara` marker moved.

How the copies compared:

- The gate program was byte-identical.
- The query entries were 5 in `daemon` and 6 in `mcp`. The 5 shared ones were byte-identical. Only `mcp` runs `broken-view`, so that suite appends it. It now stands last in the configuration, and `query list` still gives the same order.
- The gate arguments differed only in the second `--id`, which is now a parameter.
- The comparison of files had the same condition. The failure message of `mcp` now also says `from MCP`.

Every request and assertion of the two suites stays in its suite.

Proof, on Linux against the base `40f577da`:

- `pnpm run checks:fast` passed before and after, with the same 1,066 nextest and 250 Vitest cases by name.
- Run by name, `mcp` ran the same 33 tests and `daemon` the same 90, all passed.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,266 tests on both sides.
- With the rule for a missing result turned off in the shared gate program, `the_query_operations_through_mcp_as_through_the_cli` failed in `mcp` and `the_daemon_answers_each_document_operation_as_direct_mode` failed in `daemon`. The file was then restored.

Audit bugs in the moved code, kept as they are: `mara-tests-21/b1` (a differing file is listed twice in the failure message), `mara-tests-38/b2` and `mara-tests-38/b3` (`pair_mids` and `anchors` accept some wrong MIDs).

Ruled out: the shared cases in `requests.rs`, as the findings proposed. The performance suite will include that file for its requests, and would then also run for each edit of a parity case.
