---
title: Read JSON values once for all Blood hosts
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
  - mara-kmkkvf
discovered_from: mara-kmkkvf
created_at: 2026-12-28T17:59:35Z
closed_at: 2026-12-28T20:46:14Z
---

Provide a pure Blood reader and streaming interface matching the locked serde_json values and refusals. Use standard library writers only for host envelopes with matching bytes. Leave the engine writer and byte-limited paging to mara-w3a0nv.

Mara items: ADR-PORT-JSON, ADR-PORT-ENGINE, ADR-PORT-MCP, REQ-CLI-MCP-PARITY, REQ-BOUNDED-PAGES, REQ-EXTERNAL-RECORDS-AS-SUPPLIED.

Checks: Compare typed keys, duplicate keys, number range and spelling, Unicode escapes, malformed byte offsets, nesting and consecutive values. Include the 24,697 trial inputs, actual CLI and MCP messages, pure cached tests, native and WebAssembly builds, controls and doubling measurements.

**Proof** In disposable copies at eb91f398 with this change, `dev verify json` passed 21 of 21 checks: on 26,202 inputs (24,697 generated, 59 from the reader's own tests, 1,446 sent or printed by Mara) the native and WebAssembly readers gave the 84,044 answers of the locked serde_json, without a difference. `dev verify json -- --growth` passed 7 of 7. `dev blood test` ran 24 cases cold and cached all 24 on the next run, 12 of them of the reader. `dev blood check` passed, `dev verify blood` passed 99 of 99, and `dev checks` passed 1,110 nextest and 220 Vitest cases.

**Controls** A reader that takes `-0` for an integer failed one Blood test and both comparisons. A Mara without its Soufflé failed `replies/evaluated` and `replies/unavailable`. Without its entry in `scripts/test-evidence.mjs`, the marker of `reference/json.mjs` failed the evidence test.

**Reversed keys** The trial's step of 3.60 from 200,000 to 400,000 keys was CPU time read in ticks of 10 ms. In microseconds, the median of 11 runs, the trial takes 2.39 for that step. The product reader takes 81 to 119 ns for each key from 50,000 to 1,600,000 keys, against 136 to 170 for serde_json. Its largest step is 2.52, from 100,000 to 200,000, where kernel time rises from 4.5 to 11.6 ms and page faults from 4,719 to 11,002. Its instructions grow 2.01 to 2.03 times for each doubling, so the reader needed no change.

**Ruled out** `std.json.Value` alone keeps repeated keys, the spelling of numbers and lone surrogates. `std.num.parse_f64` gives the nearest `f64`, which serde_json does not always give. CPU time is no limit for growth, because page faults come in steps.
