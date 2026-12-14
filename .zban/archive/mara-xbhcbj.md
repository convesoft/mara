---
title: Report the ordinary Soufflé relation width limit consistently across hosts
status: done
type: bug
discovered_from: mara-8bwjy2
created_at: 2026-12-14T12:57:12Z
closed_at: 2026-12-14T13:12:34Z
---

At 4a0dcdf a gate condition with a Mid followed by 21 number columns returns a failed outcome with its row. Adding a 22nd number column gives unavailable and a program-fault containing a C++ assertion and the native build path. The Chromium build prints different text. PR #107 handles provenance only, where metadata reduces the available width.

- [x] Reproduce the 22 and 23 column boundary with the pinned CLI and browser. Give the same actionable diagnostic on ordinary evaluation under REQ-PROGRAM-FAULTS-REPORTED and REQ-SAME-RESULT-ON-EVERY-HOST, without exposing build paths.
- [x] Preserve the distinct provenance diagnostic, unrelated errors, work counts and unavailable outcome on runtime faults.

## Summary of Changes

The CLI and Chromium now report the 22-column limit and suggest splitting wide relations on a shared key. The gate and its items stay unavailable. The provenance message from #107 is unchanged.

At 71ad620 the new host test exposed different assertions and build paths at 23 columns. Both hosts now agree at 22 and 23 columns for gates and 20 and 21 for reports. Of 14 CLI requests, only the 23-column gate message changed. All exit statuses and work counters matched, including for unused relations, type errors and runtime faults.

`pnpm run checks:fast` and `pnpm run checks` passed, including 33 release tests. Both Soufflé smoke tests, Mara project fix, schema and project validation, enforcement checks and `zban check` passed.

Mara items: REQ-PROGRAM-FAULTS-REPORTED, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-EXPLAIN-OUTCOMES, ADR-SOUFFLE-AS-PROCESS.

## Decisions made

- Match the first line of Soufflé 2.5's runtime fault and give advice for the active mode. Checking declarations first would reject unused relations and hide compile errors.
