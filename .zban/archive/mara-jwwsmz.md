---
title: Make weak tests of five small mara suites fail when the behavior they name breaks
status: done
type: task
tags:
  - slop-audit
related:
  - mara-8ddxh4
created_at: 2026-12-25T22:20:50Z
closed_at: 2026-12-25T22:34:05Z
---

## Goal

Tests of the suites `programs`, `facts`, `validation` and `version` of the `mara` crate, and the MID pairing that `mcp` and `daemon` share, pass today even when the behavior they name is broken. After this change each of them fails when it breaks. Only test files change.

## Context

The repository audit listed them as `mara-tests-27/f6`, `mara-tests-28/f1`, `f4`, `f5`, `f6`, `f8` and `f9`, `mara-tests-29/f2`, `mara-tests-30/f1` and `f5`, `mara-tests-17/f15`, `mara-tests-38/f7`, `mara-tests-44/f3` and `mara-tests-45/f7`, `f8` and `f10`. The findings of the `template` suite have their own issue.

They cover REQ-EXPLAIN-OUTCOMES, REQ-PROGRAM-FAULTS-REPORTED, REQ-PROGRAMS-ONLY-COMPUTE, REQ-OUTPUT-FILE and REQ-CLI-MCP-PARITY. No contract changes.

## Tasks

- [x] Strengthen the assertions that the 16 findings name.
- [x] Break the product code for each one, and see the old test pass and the new one fail.
- [x] Run each strengthened test ten times in a row.

## Summary of Changes

- `27/f6`: the empty diagnostics are read from the JSON itself, so a missing field is no longer an empty list.
- `28/f1`: each explained rule has its exact leaves, and each step that Soufflé makes rests on facts at their lines.
- `28/f4`: the five rows of the gate are named. `28/f5`: the shared-MID leaf is that of REQ-B. `28/f6`: the message ends with the source line, the exact spaces and `^`.
- `28/f8`: each faulting probe has the kind of its fault, so a host failure is no pass. `28/f9`: the rows of a probe whose native run failed only in its explanation are compared.
- `29/f2`: `mara` must end within 10 s of the signal. The time limit of the evaluation is 30 s.
- `30/f1`: `query gate` and `query report` get an `--id`, and every refusal names `--output`. `30/f5`: the newline and the tab are read from a returned column.
- `17/f15`: the folded values are literals from "Fact bridge" in `docs/rules/index.mara.md`.
- `38/f7`: `pair_mids` pairs valid MIDs only, and a `:mid:` value that a conversion keeps is compared literally. The helper is now in `support/parity.rs`.
- `44/f3`: a stale path in a table cell must be reported at its line. The check of the test's own files is gone.
- `45/f7`: `--project` with an absolute path is given outside that project. `45/f8`: a user that can read mode 000 fails the test, as in the other permission tests. `45/f10`: the JSON refusal is parsed from stdout.

## Proof

- For each finding the product code was broken in source, one break at a time, and restored. The old test passed and the new one failed. `45/f8` was run as simulated root with `unshare -r`.
- No product change was found that lets the old `pair_mids` pass with a malformed MID, because the writer refuses such a MID. Only the kept MID has that proof.
- The five suites passed 10 of 10 runs.
- `pnpm run checks:fast` passes, with the same 781 tests of `mara` by name as the base.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.

Ruled out: a fixed choice for the row that proves `any(_)` or `flag()`, because the rules leave that choice to Soufflé.
