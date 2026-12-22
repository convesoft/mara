---
title: Follow a conditional path of a Rust module to its tests
status: todo
type: bug
priority: low
discovered_from: mara-r1cdry
created_at: 2026-12-22T17:34:08Z
---

The test query does not see `#[cfg_attr(windows, path = "sys_windows.rs")] mod sys;`. A case that ran the test in `sys_windows.rs` counts for a test of the same name in `sys.rs`, so `tests-passed` can pass for a test that did not run. This needs a report from the platform of the conditional path.

- [ ] Capture the path in queries/rust/tests.scm, so that a case that fits both files is `ambiguous`
- [ ] Merge the query, then name its commit in the catalog, .mara/config.toml and docs/results.mara.md
- [ ] Remove the limitation from docs/results.mara.md
