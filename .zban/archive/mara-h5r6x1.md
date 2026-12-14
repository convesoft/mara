---
title: Investigate the cost of explaining many rows of one relation
status: done
type: task
discovered_from: mara-j4preg
created_at: 2026-12-14T12:01:14Z
closed_at: 2026-12-14T13:35:35Z
---

On the hub project in gate_and_proof_growth_per_doubling, use incoming(m,s) :- edge(_,s,m,_,_), item(s,_,_,_,_,_), title(s,t), folded(t,_). At 16,000 incoming rows query report exceeded the default 10 s even with indexed leaves. Soufflé 2.5 used about a core. ExplainProvenanceImpl.h calls findTuple for each command and iterates the output relation from the beginning.

- [x] Determine whether the pinned interpreter can avoid the scan without changing proof selection, diagnostics or evaluation limits. Record the result against REQ-EXPLAIN-OUTCOMES and REQ-NEAR-LINEAR-SCALING.

## Summary of Changes

Soufflé 2.5 has no console command that retrieves the same root proofs without repeated scans. See ADR-SOUFFLE-ROOT-PROOFS for the trade-off and the effect on REQ-EXPLAIN-OUTCOMES and REQ-NEAR-LINEAR-SCALING. No change to the interpreter, Mara, the scaling fixture or its acceptance limit.

## Reproduce

1. In a disposable directory, use `Hub::generate` from `crates/mara/tests/support/corpus.rs` at sizes 1, 2, 4, 8 and 16. Use the config and declarations from `gate_and_proof_growth_per_doubling` in `crates/mara/tests/performance/scaling.rs`. Replace the entire `incoming` rule and tag helpers with the rule above. Keep the original program for comparison at 1, 4 and 16.
2. Run `cargo run --quiet --bin mara -- --no-daemon query report links --project "$hub" --id REQ-HUB --format json --limit 1 --debug-stats` from the checkout. Give the run its own empty `TMPDIR`. While the child runs, copy its `mara-evaluation-*` directory for replay.
3. In the copy, feed `format json`, `explain __mara_ready()` and `exit` on separate lines to the worktree's `target/souffle-2.5/souffle --no-preprocessor -l "" -t explain wrapper.dl`. Read `out/incoming.json`. Replay twice with one `explain incoming("m","s")` per row before `exit`, substituting the two MIDs. First repeat the first pair for every command, then use each pair once in sorted order. Stop each process at 10 seconds. Count complete JSON replies after the readiness reply.

## Proof

One run per case on Linux at 1b4d613 under exclusive Berth. CPU seconds include user and system time. The first two columns of times sample the debug CLI and its child separately from `/proc` every 5 ms. The replay columns use child resource usage with no Mara process. These are diagnostic samples, separate from the release scaling check.

| Rows | Mara | Child | Report exit | Replay first | Replay distinct | Complete distinct proofs |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 0.60 | 0.56 | 0 | 0.355 | 0.532 | 1,000 |
| 2,000 | 1.06 | 1.49 | 0 | 0.710 | 1.389 | 2,000 |
| 4,000 | 2.00 | 4.39 | 0 | 1.420 | 4.153 | 4,000 |
| 8,000 | 3.27 | 7.82 | 1 | 2.833 | 9.956 at cutoff | 6,589 |
| 16,000 | 4.97 | 7.55 | 1 | 5.673 | 9.897 at cutoff | 6,099 |

Each report ran the program once in one subprocess. All returned `failed`, empty diagnostics and the same first four leaves with their document locations. The original wide proofs retained those leaves plus 64 tag leaves and exited 0 at all three sizes. At 16,000, a separate report with the result key and cursor offset 15999 returned `unexplained` with the 10 s limit and the same failed outcome.

Every complete replay proof matched the requested pair and had edge, item, title and folded leaves. In `src/include/souffle/provenance/ExplainProvenanceImpl.h`, `explain` calls `findTuple` before expanding a proof. Even piped commands repeat the lookup. On the 1,000-row replay, `query` returned true, `subproof incoming(0)` reported no subproof and `measure incoming` printed sampled sizes and times.

Both `pnpm run checks:fast` and `berth --exclusive pnpm run checks` passed, including all 33 release tests that ran. After merging bdaf0f4, project fix found nothing to change. Schema and project validation found no errors or warnings. The enforcement map has no missing proof for accepted items. Both requirements link to the hub scaling test.

## Decisions made

- Keep the existing proof selection, order, diagnostics and limits. Compare distinct roots with repeated requests for the first tuple to isolate lookup cost. The wide-proof test measures a different workload.
