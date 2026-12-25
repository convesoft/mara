---
title: Name two avoidable waits in the agent rules
status: done
type: task
created_at: 2026-12-25T12:09:28Z
closed_at: 2026-12-25T12:09:28Z
---

Goal: agents stop waiting for two things that the rules can avoid.

Context: asked for by the maintainer on 2026-12-25 in an audit of slow tool calls, over the transcripts of 2026-12-13 to 2026-12-25.

- [x] Run one suite with `--workspace --test <suite> -E 'package(=mara)'`. The filter matters because `template` and `programs` exist in several crates, and the rule names what `hosts` and `performance` need besides. After a workspace build, `-p mara --test code` took 10.3 s to build and the `--workspace` form 0.4 s, one run each. In a target directory without builds of the other features, `-p mara` compiled 44 crates. The cause: `napi` turns on features of `rustc-hash` and `syn` that `mara` alone does not. 318 commands in the transcripts selected `-p mara`.
- [x] Start `scripts/refresh-coverage-baseline.sh` in the background. Ten runs held an agent for 16.5 minutes in total, up to 231 s each.

## Summary of Changes

Two sentences in `AGENTS.md`. Proof: `pnpm run checks:fast`, exit 0.

Ruled out: `resolver.feature-unification = "workspace"`, which Cargo 1.100 ignores without a nightly flag, and enabling the features in `mara`, which cannot reach `syn` in procedural macros without an unused build dependency.
