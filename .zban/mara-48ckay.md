---
title: Explain gate rows whose proof reaches a relation that Soufflé makes
status: in-progress
type: bug
priority: high
discovered_from: mara-xb8wrv
created_at: 2026-12-23T15:38:11Z
---

`query report tests-passed --id <ID>` gives no proof for a contract whose linked test is `not_run`. The row reads `provenance mode aborted: Soufflé failed without a message`, and the command exits 1. `query gate` and its outcomes are right. It happens with the lean rules of main at fc4a809, in every language.

## Cause

The first diagnosis blamed relations without columns. The controls below rule that out.

The parser of Soufflé 2.5's provenance console accepts a relation name of letters, digits, `_`, `.` and `-` only (`parseTuple` in `Explain.h`). For any other name it returns no arguments, and the `subproof` command then reads the first of them, past the end of an empty vector. Soufflé makes relations with such names. For a rule with an atom that shares no variable with the rest, such as `the_candidate(_)` in the `not_run` rule of `rules/results.dl`, it adds `+disconnected<n>()`. For a relation used only for its existence it can add `+?exists_<name>()`. At its depth limit the proof ends in `subproof +disconnected1(1)`, and Mara's explainer sends that command (`subproof_command` in `crates/mara-engine/src/evaluation/explain.rs`).

| Command in the unpatched console | Relation | Result |
| --- | --- | --- |
| `subproof flag(0)` | declared, no columns | proof |
| `subproof fl?ag(0)` | declared, one column | exit 139 |
| `subproof +disconnected0(0)` | made by Soufflé, no columns | exit 139 |

Any project rule of that shape has the same fault. Save this as `n.dl`, where `d` keeps Soufflé from reducing the atom to an existence check:

```
.decl a(x:symbol)
.decl c(x:symbol, y:symbol)
.decl d(x:symbol)
.decl r1(x:symbol)
.decl r3(x:symbol)
.output r3
a("x").
c("now", "y").
d(x) :- c(x, _), !a(x).
r1(x) :- a(x), d(_), !c(x, x).
r3(x) :- r1(x), x != "q".
```

Run `souffle --no-preprocessor -t explain n.dl` with `format json`, `setdepth 3`, `explain r3("x")` and `subproof +disconnected0(0)`, which that proof names. Soufflé exits 139.

## What was tried

- `explain +disconnected1()` answers `Relation not found`, because the console cannot parse that name either.
- `setdepth 100000` before `explain` gives the whole proof in one reply without a subproof. Its cost on deep recursive proofs is not measured. Rejected: it hides the fault behind an arbitrary depth and lets one reply grow past the bound on proof steps.

## Tasks

- [ ] Explain a row whose proof reaches a relation without columns at the depth limit, on the native and WebAssembly hosts
- [ ] Test `query report tests-passed` on a `not_run` row of the lean template
