---
title: Select the affected tests with dev test --variant affected
status: done
type: task
created_at: 2026-12-27T17:42:42Z
closed_at: 2026-12-27T17:51:37Z
---

Goal: `dev test --variant affected` replaces `dev test --affected` and runs the same tests, still through Nx and nx-rust. It implements ADR-DEV-COMMANDS.

`dev` drops the key `affected`, the placeholder `{base}` and the flags `--affected` and `--base` before version 1.0, because a variant does the same job. The maintainer agreed to this on 2026-12-27. `dev` 0.4.0 already supports the variant.

- [x] `dev.toml` declares the variant `affected` of `test`, and no `affected` key.
- [x] AGENTS.md and `docs/distribution.mara.md` name the new call, and how a caller names another base.
- [x] Both calls select the same projects and tests, also on a branch behind `origin/main` and for uncommitted and untracked files.

## Summary of Changes

`dev.toml` declares the variant `affected` of `test` in place of the key `affected`. AGENTS.md and `docs/distribution.mara.md` name the new call, what counts as the change, and the direct command for another base. It implements ADR-DEV-COMMANDS, which needs no change.

Proof, with `dev` 0.4.0 and Nx 24.0.6: a scratch clone declared both forms and was one commit behind `origin/main`, where the missing commit changed `packages/mara-npm`. `dev test --affected` and `dev test --variant affected` ran without the Nx cache on the same tree. The Nx tasks and the case names in the JUnit and Vitest reports were identical each time:

| Change | Cases with either call |
| --- | --- |
| Only `dev.toml`, committed | 7 |
| And an uncommitted line in `crates/mara/src/cli/guide.rs` | 102 |
| And the same line committed | 102 |
| `dev.toml` and an untracked file in `packages/mara-npm/tests/` | 1,153 |

- The first three did not select `mara-npm`, so the commit that only `origin/main` has does not count.
- Without a change, neither call runs a task. `dev` said so itself, and now Nx does.
- `dev checks` exits 0.

Ruled out: another base after the call. `dev` accepts `--base` for a variant only after `--`, and Nx then gets the option twice and fails with `revision.startsWith is not a function`. `pnpm run test:affected --base=<revision>` works, so the document names it.
