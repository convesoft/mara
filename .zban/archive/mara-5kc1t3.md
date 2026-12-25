---
title: Remove repeated comments, dead code and wordy idioms from the mara crate
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T16:33:23Z
closed_at: 2026-12-25T16:40:49Z
---

Goal: the sources under `crates/mara/src` carry no comment that repeats the code, no dead code, no wrapper that does nothing and no wordy idiom, and the CLI, the MCP server and the daemon behave exactly as today.

Context: a full audit of the repository found 121 mechanical findings in 50 files of `crates/mara/src`. This issue applies 95 of them. The rest stay out:

- 22 findings remove a guard for a state that cannot happen. Guards have their own pass, because removing one can turn a quiet fallback into a panic.
- `mara-src-04/f16` and `mara-src-12/f7` remove clones. The change that turns on `clippy::redundant_clone` fixes them.
- `mara-src-10/f4` changes an error message, which is behavior.
- `mara-src-18/f2` needs an edit in `crates/mara-wasm/src/lib.rs`, which another change edits.

The edited code implements, among others, REQ-MINIMAL-REWRITE, REQ-REFUSED-EDIT-CHANGES-NOTHING, REQ-INTERRUPTED-EDIT-LOSES-NOTHING, REQ-CONVERT-DIRECTIVE-CORPUS and REQ-UNAVAILABLE-NOT-PARTIAL. No contract changes.

- [x] Apply the 95 findings
- [x] Show that no test, marker or check is lost, and that the `wasm32` checks and the performance test pass

## Summary of Changes

95 of the 121 findings are applied in 48 files of `crates/mara/src`, 209 lines fewer. No output, message or exit status was changed on purpose. `write.rs`, `grammar.rs`, `grammar/module.rs` and `rules/sandbox/tests.rs` are sensitive paths, so the change needs `thermo-nuclear-review`.

Proof, all on the final sources:

- `pnpm run checks:fast` passes. The same 1,066 nextest cases and 234 Vitest cases of `mara-npm` pass before and after, compared by name.
- `mara-engine:build:wasm32`, `mara-wasm:lint:wasm32` and `mara:test:performance` (49 cases) pass.
- `verification-changes` and `test-changes` against `10968159` return only their `complete` rows. No `@mara` marker is lost or moved.

Ruled out:

- Replacing `CodeFacts::relations()` in the marker lookup. That would leave a public engine function without a caller.
- A saturating length for the output buffer of a rule program (`mara-src-18/f2`). It needs an edit in `crates/mara-wasm/src/lib.rs`.

Known bugs in the edited files stay as they are, among them the setgid loss in `caller.rs`, the entry race of a daemon query in `cli/query.rs` and the overwritten schema file in `convert.rs`. The conversion bug found while working is mara-mwgwmr.

After the review, three comments were corrected, in `cli/mcp.rs`, `cli/daemon/server.rs` and `write.rs`. No code changed, and `pnpm run checks:fast` passes again. The `wasm32` checks and the performance test were not repeated.

The second review led to two more corrected comments, in `cli/author.rs` and `inputs.rs`. Every comment that the change adds was then compared with the code. `pnpm run checks:fast` passes.

The third review led to four more corrected comments, in `inputs.rs`, `caller.rs`, `write.rs` and `convert/config.rs`. `pnpm run checks:fast` passes.

The fourth review led to the removal of one false sentence in `convert/config.rs`. `pnpm run checks:fast` passes.
