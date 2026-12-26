---
title: The code, relink and daemon suites do not pass in an optimized build
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:32Z
---

In an optimized build, 13 tests of the suites `code` and `relink` fail although nothing is wrong, and the `daemon` suite does not pass the lint because of the unused import `finish` in `deadlines.rs` and `watches.rs`.

A contributor who runs these suites optimized cannot tell these failures from real ones. CI runs only the performance suite optimized, so nothing reports them.

```sh
cargo nextest run --release --no-fail-fast -p mara --test code --test relink
cargo clippy --release -p mara --test daemon -- -D warnings
```

Cause: the tests need hooks that only a debug build has, and carry no `#[cfg(debug_assertions)]`. Some stop a write at a pause point. Others make a grammar stall, fail to load or run out of time, such as `crates/mara/tests/code/grammar.rs:670-687` and `code/facts.rs:722-750`. Other tests with the same needs carry the attribute. The two imports are used only by tests that do.

The test `facts::a_process_loads_a_grammar_once_and_only_for_code_links` (`crates/mara/tests/code/facts.rs:474`) passes in an optimized build without checking how often the grammar is loaded, because `MARA_TEST_GRAMMAR_EVENTS` is also a hook of debug builds.

See ADR-NX-RUST-TASKS in [decisions](../docs/decisions.mara.md).

Checked: the lint fails at `9c3a8261`, whose Rust code is that of `ac3da879`. The first command ran there too: 102 of 115 tests passed. Ten of the failing tests are in `code/edits.rs`, `code/facts.rs` and `code/grammar.rs`, and three in `relink/interrupted.rs` and `relink/safety.rs`.

- [ ] Both commands pass, and the tests that need a debug build are left out of an optimized one by name, not by an early return
- [ ] The test of the grammar loads is left out too, or its name and comment say what it checks in such a build
- [ ] The debug build runs the same tests as before
