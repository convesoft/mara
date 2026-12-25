---
title: Name two avoidable waits in the agent rules
status: done
type: task
created_at: 2026-12-25T12:09:28Z
closed_at: 2026-12-25T12:09:28Z
---

Goal: agents stop waiting for two things that the rules can avoid.

Context: asked for by the maintainer on 2026-12-25 in an audit of slow tool calls, over the transcripts of 2026-12-13 to 2026-12-25.

- [x] Run one test suite with `pnpm nx run mara:test --test <suite>`. It took 3.1 s for the suite `init` in a warm worktree and builds the packages that `hosts` needs. The transcripts hold 318 Cargo commands with `-p mara`, against 47 Nx commands. Like `-p mara`, it selects other features than a workspace build, because `napi` turns on features of `rustc-hash` and `syn`. Its first run therefore compiled dependencies again, for 43 s. mara-md3q99 removes that by copying builds of both selections.
- [x] Start `scripts/refresh-coverage-baseline.sh` in the background. Ten runs held an agent for 16.5 minutes in total, up to 231 s each.

## Summary of Changes

Two rules in `AGENTS.md`. Proof: `pnpm run checks:fast`, exit 0.

Ruled out: `resolver.feature-unification = "workspace"`, which Cargo 1.100 ignores without a nightly flag, and enabling the features in `mara`, which cannot reach `syn` in procedural macros without an unused build dependency. A rule for `cargo nextest run --workspace --test <suite>`: it needs a filter by crate and exceptions for `hosts` and `performance`, which Nx makes unnecessary.
