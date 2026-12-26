---
title: Remove the component size count from the cycle search of the engine
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T11:16:49Z
closed_at: 2026-12-26T11:43:55Z
---

## Goal

`Checker::cycles` in `crates/mara-engine/src/validation/checks.rs` loses a count that cannot change its answer, and reports the same cycles for every input.

## Context

Audit unit `guards:later-engine`, finding `engine-src-24/f5`. The search counts the nodes of each strongly connected component and calls an edge cyclic when both ends share a component and either the component has more than one node or the edge is a self-loop. An edge whose ends differ and share a component already shows two nodes in it, so the second condition holds whenever the first does.

No behavior and no Mara item changes.

- [x] The argument holds for the numbering of `components` and the content of `ends`
- [x] The count and the condition on it are gone
- [x] The old and the new search report the same cycles over generated graphs
- [x] The local checks, both `wasm32` checks and the performance suite pass

## Summary of Changes

`cycles` skips an edge only when its ends lie in different components. The `size` vector, its counting loop and the closure `cyclic` are gone.

Ground: one writer. `component` and `ends` are local to `cycles`. `ends` gets each pair from `node`, which returns the index of a list in `adjacency`, and the same step adds the edge to that list. `components` visits every node and gives all members of one strongly connected component the same number, which no other component gets. So two different ends with one number are two nodes of one component, and equal ends are a loop.

## Proof

- The old and the new `cycles` gave equal findings and equal work counts on 266,066 graphs, in a test inside the crate that is not committed: all 66,066 graphs of one to four nodes with loops, and 200,000 random graphs of up to 24 nodes with repeated edges, half in item order and half in any order. Of these, 181,922 have a loop, 52,472 a two-node cycle, 91,681 nested cycles, 96,604 several cycles and 195,755 a linked node in no cycle. The items reported also match a separate search for the nodes that reach themselves.
- `pnpm run checks:fast` passes with 1,095 nextest and 253 Vitest cases, before and after.
- `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` pass.
- `mara:test:performance` passes all 49 tests under `taskset -c 4-7`, the fast cores of the 8-core laptop.
- `verification-changes` and `test-changes` report only their `complete` rows. No marker was lost or moved.
