---
title: Keep external input completeness separate from code scan completeness
status: done
type: bug
priority: high
parent: mara-qzp1gd
blocked_by:
  - mara-99bncc
discovered_from: mara-e9va9c
created_at: 2026-12-16T06:44:40Z
closed_at: 2026-12-16T07:38:53Z
---

A consumer that lists `inputs = ["code"]` gives two sources the same `source_complete("code")` fact. Either source can make a gate reach a verdict while the other is incomplete. Only this collision from mara-e9va9c blocks 0.4.0. Its unread-file diagnostic cleanup from mara-dskbzq stays deferred.

## Reproduce at 4862672

Use a custom gate that declares `.decl code(x:symbol)` and reads `code_link`. Run each case in a disposable project.

1. Make `src/demo.rs` unreadable. The gate uses `!source_complete("code")` to report unavailable. With `--input code=test` it reports `io-error` and is unavailable. Add `--complete code` and the gate wrongly fails despite the read error.
2. With zero code files, fail if `!code("required")` and `source_complete("code")` both hold. Supplying only `--input code=partial` produces a failure without any completeness claim. Rename the consumer input, external relation and request key to `code_record`. The gate stays unavailable until `--complete code_record`, then fails. Both configurations pass `project validate` with zero errors.

Refusing only `--complete code` leaves the second case open.

## Decisions made

The maintainer approved reserving `code` as a consumer input during rule planning (mara-99bncc). Both release candidates accept this name in custom consumers. No shipped template uses it as an input.

ADR-RESERVE-CODE-SOURCE keeps the inputs of a refused consumer empty for other entries of the same program. Dropping those declarations caused a Soufflé compile warning and broke an unrelated query.

## Acceptance for 0.4.0

- [x] Document the reservation and migration under REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-CODE-MARKER-LINKS and REQ-PROJECT-AUTHORED-LOGIC.
- [x] Exercise both directions with and without code links across gates, queries, views and their reports. Neither source can certify the other or produce a definitive pass, failure or answer based on missing facts.
- [x] When planning an affected entry, reject `code` in `inputs` whether or not its program reads code links. Both `project validate` and execution must report `invalid-relation` at the input configuration line and advise renaming the input, external relation and request key together, for example to `code_record`.
- [x] Preserve project loading, unrelated reads and `mara.dl` v1. Keep an internal `.decl code` helper legal when it is not a consumer input. Check ordinary inputs such as `code_record` with and without explicit completeness, and complete and incomplete code scans.
- [x] Exercise the real CLI and check parity on the applicable MCP or browser paths. Retain the affected work counters and scaling checks.

## Summary of Changes

The planner refuses the exact input name `code` before a request can supply records. The diagnostic tells authors to rename the input, external relation and request key together. The fact bridge stays at version 1.

Reproduced both incorrect gate failures on ccfa34d. After the fix, all 16 CLI cases across execute, view, gate and report, with and without code links, reported the offending input line with zero program runs and subprocesses. Validation reported each reserved input. A sibling query still returned its subject.

The CLI and MCP agreed on validation, the refusal, unrelated reads and an internal helper. With `code_record`, the gate failed only when both sources were complete. An unreadable file or partial records left the outcome unavailable. Schema and project validation, enforcement checks and `pnpm run checks:fast` passed.
