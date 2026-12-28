---
title: Record how a port to Blood loads grammars
status: done
type: task
parent: mara-2h3wx1
created_at: 2026-12-28T15:15:13Z
closed_at: 2026-12-28T15:17:29Z
---

**Outcome.** The maintainer's decision of 2026-12-28 on the first question of the epic is a Mara decision, ADR-PORT-GRAMMARS, beside ADR-PORT-HOSTS.

The maintainer accepted the recommendation: a port calls the C libraries tree-sitter and Wasmtime through FFI and keeps the pinned grammars. They also asked to keep the prototype on a branch that is not merged.

- [x] Add ADR-PORT-GRAMMARS to `docs/distribution.mara.md`
- [x] Tick the question in the epic and name the decision and the branch
- [x] Push the prototype to `prototype/blood-grammars`

## Summary of Changes

- ADR-PORT-GRAMMARS records the decision, and the first question of the epic is ticked.
- `prototypes/blood-grammars` on the branch `prototype/blood-grammars` holds the Blood program, the Rust reference, and scripts that build and compare them.
- Proof: `dev checks` passed. A build from the branch gave the same output as the Rust code for all 13 grammars, with 40 of the SQL files and all files of the other lists.
- Ruled out: `pkg/tree_sitter` of Blood 0.0.25, for the reasons in the decision.
