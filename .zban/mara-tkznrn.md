---
title: Remove the checks in the engine that guard a state that cannot occur
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-26T09:50:34Z
---

## Goal

Remove the checks in `crates/mara-engine/src` whose state a type or the only writer of a value rules out. Add no place that can panic and change nothing a user sees.

## Context

The audit lists 30 findings of the group `impossible-case` for the engine. A finding whose removal needs an index, an `expect` or an `unreachable!` where `main` falls back stays as it is: it needs a type that carries the invariant.

Known bugs in the edited code keep their behavior: `config.rs` prints the credentials of a refused repository URL, `read/node.rs` can mark a complete value as partial, and `program/parser.rs` names a misplaced `.include` or `.override` misleadingly.

## Tasks

- [ ] Apply each finding that a type or one writer proves, and record why the others stay
- [ ] Compare tests and verification links with the base
- [ ] Run `checks:fast`, both `wasm32` checks and `checks`
