---
title: Gates, queries and explanations do no quadratic work and serialize a proof once
status: done
type: task
parent: mara-qzp1gd
created_at: 2026-11-20T20:22:51Z
closed_at: 2026-12-14T12:06:48Z
---

Goal: the engine's evaluation and read paths named below are linear in their input, and a proof is written once.

Context: Found by the maintainer's code audit of 2026-11-20 (at `a5f8ec0`, then `a5f8ec0..c6a9706`), filed at the maintainer's request. Locations were checked at `c6a9706`. Items: `docs/rules/evaluation.mara.md#evaluation-limits-and-errors`, `docs/rules/index.mara.md#query-requests-and-results`, the release scaling tests, `docs/performance.mara.md#measure-work-and-scaling`.

- [x] `crates/mara-engine/src/evaluation/gate.rs`, `judge`: remove the quadratic pass
- [x] `crates/mara-engine/src/read/query.rs:107`: `mids.contains(&mid)` on a `Vec` for every row; use a set
- [x] `crates/mara-engine/src/evaluation/explain.rs`, `Leaves::location`: it searches `relation.rows` for the row whose values it was just handed; pass the row's values and do not search
- [x] The same file, `folded` leaves: index the `title` and `field` rows once in place of scanning both tables for every leaf
- [x] The same file, `Node::write_json`: write into the output directly, without a `String` per child at every level, and do not serialize a proof twice (once for the size limit, once for the output)
- [x] `crates/mara/src/rules/explain.rs`: the reply buffer is parsed again from its first byte whenever a chunk ends with a closing brace; keep the position

Done when the items are done, results and work counts are unchanged, and a scaling test covers `query gate` and `query report` on rows and proofs large enough to show quadratic growth.

See REQ-NEAR-LINEAR-SCALING, REQ-EXPLAIN-OUTCOMES, ADR-MARA-COMPUTES-GATE-OUTCOME.

## Summary of Changes

Indexed gate and query rows, reused checked proof JSON, and tracked the position in partial Soufflé replies. REQ-NEAR-LINEAR-SCALING and REQ-EXPLAIN-OUTCOMES have new behavioral checks. The gate and report choices are recorded in ADR-MARA-COMPUTES-GATE-OUTCOME and ADR-SOUFFLE-AS-PROCESS.

## Proof

Compared 391bcbf with this change in the release performance harness on the same disposable projects. After one warm-up pair, alternated five base and head runs per size. The temporary comparison measured process CPU through cli::run, then compared exit status, stdout and stderr including all counters. All 45 timed pairs matched byte for byte with zero errors, one program run and one subprocess each. At 16,000 sources the gate and query name all 16,000 items. The report explains 160 rows with 10,240 folded tag leaves before returning the first page.

Median CPU milliseconds (range) and growth per doubling since the preceding size. The limit is 2.3×.

| Operation | Sources | Base ms | Growth | Head ms | Growth |
| --- | ---: | ---: | ---: | ---: | ---: |
| gate | 1000 | 20.4 (19.9 to 21.1) |   | 18.4 (18.2 to 18.8) |   |
| gate | 4000 | 85.3 (81.7 to 89.8) | 2.04× | 59.5 (57.8 to 62.1) | 1.80× |
| gate | 16000 | 941.7 (915.2 to 945.9) | 3.32× | 257.8 (255.6 to 260.2) | 2.08× |
| execute | 1000 | 18.9 (18.7 to 19.1) |   | 17.9 (17.4 to 18.1) |   |
| execute | 4000 | 69.2 (68.0 to 69.7) | 1.91× | 56.9 (55.3 to 62.6) | 1.78× |
| execute | 16000 | 459.9 (454.6 to 504.7) | 2.58× | 251.5 (248.6 to 252.5) | 2.10× |
| report | 1000 | 39.9 (39.6 to 40.4) |   | 37.8 (36.9 to 38.3) |   |
| report | 4000 | 123.8 (121.4 to 127.1) | 1.76× | 103.3 (101.3 to 109.5) | 1.65× |
| report | 16000 | 817.7 (792.2 to 863.3) | 2.57× | 411.4 (409.8 to 416.7) | 2.00× |

The CLI and interpreter share the CPU cost. In a separate trial with all 16,000 incoming rows, Soufflé used about 96% of a core at the 10 s limit. Its findTuple scans the relation for each command. The paired runs use the same smaller output relation and wider proofs on both builds with the default limits.

Both checks:fast and the full checks passed, including 33 release tests, the WebAssembly build and lint, and the native and WebAssembly smoke runs. Schema and project validation found no errors or warnings. The enforcement map has no missing proof on accepted items.

## Decisions made

- Keep the first occurrence of each requested item for gates. Use sorted distinct MIDs for query cursor keys and keep the configured relation order within each role.
- Use the matched row for a fact's location. Index folded holders on demand by original text. A missing or ambiguous holder takes precedence over a valid one, with title errors before field errors.
- Track nesting, quotes and escapes across chunks. Let serde_json decode each complete object and diagnose malformed or truncated input.
- Share the proof tree and its size-checked JSON across pages and charge both to the session. Rebuilding the bytes for output would serialize the same proof twice.
- Use one source per document for reports and 64 folded tag leaves per proof. Asking for every source hits Soufflé's per-command scan (mara-h5r6x1). Splitting the tag checks across eight rules avoids a provenance arity fault (mara-8bwjy2).
