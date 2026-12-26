---
title: File the defects that the cleanup of the code and its tests met and left
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T11:26:04Z
closed_at: 2026-12-26T11:33:09Z
---

Goal: every defect that the pull requests of the cleanup met and did not fix is an issue that someone can pick up without their reports, or this issue says why it needs none.

Context: the pull requests from #365 to #426 merged repeated code, removed dead code and strengthened weak tests. Their authors and reviewers noted 57 observations outside the scope of each. No code, test or page of `docs/` changes here, and no Mara item.

- [x] Check each observation against `main`
- [x] File it, add it to the issue that tracks it already, or give the reason for neither
- [x] `zban check` passes

## Summary of Changes

57 observations were checked against `main` at `9c3a8261` and `ac3da879`, which hold the same Rust code. 33 became 25 new issues, 8 were added to 5 existing issues, and 16 need none.

- New: mara-0m22v6, mara-0zgqj8, mara-17mfnq, mara-36t64a, mara-5sptf6, mara-78wg9a, mara-bcvz8k, mara-c5t3ns, mara-deesfv, mara-g4vtbz, mara-g6csxr, mara-m7r8bs, mara-nysskf, mara-p08jkw, mara-pypvev, mara-q19hkw, mara-rc959k, mara-sbqhan, mara-tr2xrv, mara-w01ag4, mara-wg322e, mara-wvv3aa, mara-x0c1qw, mara-xbrxgh, mara-znbke9.
- Added to: mara-32bkj5, mara-c04k4m, mara-gddmkt, mara-hdfrd8, mara-swz4jr. One further correction went to mara-0zd3h5.

No issue, with the reason:

- Tests that leave no coverage. `cargo-affected` always runs a test without coverage data, and the page on distribution says so.
- A flag added to a CLI operation would be missing from its MCP tool. The test `every_document_operation_is_a_tool_with_its_arguments_and_options` fails then. Shown with a temporary flag on `schema list`.
- `project validate` in the checks starts a daemon. It runs with `--no-daemon`, and no other step was found that starts one.
- Printed statistics for `item list --id --debug-stats`. mara-dxc5wm tracks it.
- Conversion of a schema whose sections are quoted `"null"` or whose fields are text. 0.3.0 reads these sections into typed structures, so by its code it refuses such a schema. It was not run.
- The rule for an item's type is written twice in the engine. Both places hold the same one expression.
- Recovery from a poisoned session lock has no test. It needs a panic under the lock, and the recovery is one standard call.
- A test in `validation/nested.rs` could read the status of the wrong document of two, because both hold it on the same line. The two documents have different paths, and the test compares the path as well.
- The helper that compares directory trees in `crates/mara/tests/init.rs` treats a link to `missing` and one to `missing/` as equal, and a failed `read_link` panics without the path. The first needs `project init` to rewrite a link by one slash and keep its time, which no code does. The second fails the test with its cause and line.
- Observations about the audit's own tools and logs. They concern no file of this repository.
- Already fixed. Pull requests 383, 404, 409 and 418.
- Two checks in `session.rs` read private state, and the written list of guide words needs upkeep. Both are kept on purpose.

Each issue says whether its defect was reproduced or only read in the code.

Proof: `zban check` reports no problems.

Ruled out: one issue for every test that fails on a busy machine. The daemon tests share the file watcher (mara-gddmkt). The browser counters, the grammar limits and the event loop do not, so each has its own cause.

Touched Mara IDs: none.
