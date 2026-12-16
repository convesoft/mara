---
title: Keep external input completeness separate from code scan completeness
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-e9va9c
created_at: 2026-12-16T06:44:40Z
---

A consumer that lists `inputs = ["code"]` gives two sources the same `source_complete("code")` fact. Either source can make a gate reach a verdict while the other is incomplete. Only this collision from mara-e9va9c blocks 0.4.0. Its unread-file diagnostic cleanup from mara-dskbzq stays deferred.

## Reproduce at 4862672

Use a custom gate that declares `.decl code(x:symbol)` and reads `code_link`. The orchestrator and Neon reproduced both directions.

1. Make `src/demo.rs` unreadable. The gate uses `!source_complete("code")` to report unavailable. With `--input code=test` it reports `io-error` and is unavailable. Add `--complete code` and the gate wrongly fails despite the read error.
2. With zero code files, fail if `!code("required")` and `source_complete("code")` both hold. Supplying only `--input code=partial` produces a failure without any completeness claim. Rename the consumer input, external relation and request key to `code_record`. The gate stays unavailable until `--complete code_record`, then fails. Both configurations pass `project validate` with zero errors.

Refusing only `--complete code` leaves the second case open.

## Acceptance for 0.4.0

- [ ] Follow the maintainer's compatibility decision and document it under REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-UNAVAILABLE-NOT-PARTIAL, REQ-CODE-MARKER-LINKS and REQ-PROJECT-AUTHORED-LOGIC.
- [ ] Exercise both directions with and without code links across gates, queries, views and their reports. Neither source can certify the other or produce a definitive pass, failure or answer based on missing facts.
- [ ] For any rejected input, check that validation and execution identify the offending configuration and explain how to fix it. Cover unrelated reads according to the chosen policy.
- [ ] Keep an internal `.decl code` helper legal when it is not a consumer input. Check ordinary inputs such as `code_record` with and without explicit completeness, and complete and incomplete code scans.
- [ ] Exercise the real CLI and check parity on the applicable MCP or browser paths. Retain the affected work counters and scaling checks.
