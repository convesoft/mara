# AGENTS.md

## Project

Mara keeps goals, requirements, decisions and risks in Markdown and checks their links to each other, to code and to tests. The Rust workspace is in `crates/`, the npm and browser packages are in `packages/`, and Nx runs every build and check. `docs/` specifies the behavior and zban tracks the work in `.zban/`.

## Workflow

- Use `$increment` for each issue, from grounding through merge. This file gives it the commands, the hand-in rules and what only this repository requires. Where the two differ, this file wins.
- Each issue has one outcome and names the Mara IDs it implements. A decision made while working goes into a Mara document, not only into an issue.
- Get maintainer approval for changes to user-visible behavior, persisted formats, scope, Accepted items, data safety or security requirements. File the question and your recommendation in an issue tagged `maintainer` that blocks yours, return yours to `todo` and continue with other work.
- Skip issues tagged `maintainer` or `deferred`.

## Mara documents

- Read and change `docs/` with the installed Mara: its MCP tools, or the `mara` CLI where a skill names a command. When your change to the rules, schema or engine makes the installed release disagree, `pnpm nx run mara:validate` decides, because it builds `mara` from your worktree.
- Start at [the docs index](docs/index.mara.md). Keep durable knowledge in `docs/**/*.mara.md` and list each page in the index. README, AGENTS.md and issues link to it.
- Keep unresolved matters as bullets under `## Open questions` on the topic page. Remove the bullet when you settle it.
- This repository uses [lean](docs/project.mara.md#ground-a-change-in-a-lean-project). Keep the [schema](.mara/schema.toml), rules and [configuration](.mara/config.toml) aligned with the shipped lean template except for the configured code languages.
- Markers count only in comments of [indexed files](docs/code.mara.md#index-code-comments): `crates/**/*.rs` and `packages/mara-npm/tests/**/*.ts`.
- Each accepted requirement, and each accepted decision with `Enforcement`, needs a `verifies` or `enforces` marker. An `implements` marker proves nothing. Report missing proof to the maintainer. Never lower acceptance or invent a waiver.
- Before committing, run `project fix`, `schema validate` and `project validate`. Inspect `query view enforcement-map` for missing or unavailable checks.

## Engineering

- The engine crate does no I/O and builds for `wasm32` ([engine](docs/engine.mara.md)).
- Every new operation ships with its work-counter and scaling tests ([performance](docs/performance.mara.md#measure-work-and-scaling)). Name CPU scaling tests with the suffix `_growth_per_doubling`.
- Tests run in disposable projects in temporary directories, with their own configuration and Git state. They never touch the checkout, global configuration or a daemon they did not start.
- A failure preserves user data and reports a diagnostic the user can act on.
- Every persisted or public format has its own version, starting at 1.
- A new test binary or a shared CLI test helper changes [suite selection](docs/distribution.mara.md#continuous-integration). Update [the script](.github/scripts/integration-scope.sh) with it.

## Commands

Run from the repository root with `NX_DAEMON=false NX_USE_LOCAL=true`. Each check is an Nx target ([ADR-NX-RUST-TASKS](docs/decisions.mara.md#01M8094G2DV9JZ35C8VRMFPWYV)) and must exit 0. Register every command for a skill in [t3.json](t3.json) with `/set-up-project-commands`. Durations are uncached runs on a 32-thread machine with warm builds.

| Name | Runs | Duration | Tests run |
| --- | --- | --- | --- |
| `test` | The full suites of every project: `pnpm run test`. | 92 s | 1,062 nextest and 204 Vitest cases. The ignored `_64x` tests stay out. |
| `test:affected` | The tests that a change can affect: `pnpm run test:affected`. Needs cargo-affected and a baseline. | 41 to 88 s | 55 and 67 of `mara`'s 777 nextest cases for two narrow edits, and about 570 for one that most tests reach, by [coverage](docs/distribution.mara.md#select-tests-locally). Whole suites without a baseline. Never stands for `test`. |
| `test:evidence` | `test`, then its reports as Mara evidence of the candidate: `pnpm run test:evidence`. | `test` and 26 s | Those of `test`, or of the projects you name. |
| `check` | Formatting, lint and types. | 17 s | None. |
| `check:assumptions` | `mara project validate` on a fresh build, and `zban check`. | 16 s | None. |

- `pnpm run checks:fast` runs the three together before submission, with `NEXTEST_PROFILE` unset. Run `pnpm install --frozen-lockfile` once in a fresh worktree.
- `pnpm run checks` adds both `wasm32` checks and `mara:test:performance` for changes to performance-sensitive code. Required CI otherwise covers them ([ADR-CI-CHECKS](docs/decisions.mara.md#01M82C8WTKTJW5PRD24K1XRBES)).
- `test` writes one JUnit report per crate to `target/nx-rust/junit/<crate>.xml` and Vitest's to `target/vitest/mara-npm.json`, and `mara:test:performance` writes its own below `configurations/performance/`. `test:evidence` [combines those of `test`](docs/distribution.mara.md#combine-the-local-test-reports). Read others with [`mara results read`](docs/results.mara.md).
- A new machine needs the [test dependencies](docs/distribution.mara.md#continuous-integration). Cache the grammars with `mara code add rust`, then the same with `typescript`.
- The checks copy Soufflé and its WebAssembly module from a [per-user cache](docs/distribution.mara.md#build-soufflé). Only a cache miss needs the Emscripten SDK, installed outside the checkout.
- Berth hooks apply [the checkout rules](.berth.toml). Without hooks, use `berth --exclusive pnpm run checks` so the performance test runs alone.

## Commits

- Conventional Commits without scopes: `<type>: <description>`, with `!` for a breaking change. Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- Commit a completed, verified change as one logical commit. Stage only intended files, and include the zban issue files the change touches.
- Never amend, force-push or push to `main`.
- Only the [release workflow](docs/distribution.mara.md#release-workflow) tags a version. An agent starts that workflow only as a dry run.

## Pull requests

You may push your issue branch, open its pull request and enable squash auto-merge without asking. Follow each pull request through merge.

1. Cut one branch and worktree per zban issue from `origin/main`. Set the issue `in-progress` in the first commit.
2. When `pnpm run checks:fast` passes, push and open a pull request to `main` from [the template](.github/pull_request_template.md). Give it a title that follows the commit rules. Write each paragraph of the description on one line and complete the `Refs:` footer with the issue ID.
3. Get an independent review of the pushed head. Review against the issue, the Mara items it names and the real workflow. Report only defects with a concrete impact.
4. When the review clears the change, enable squash auto-merge with the title and description as the commit subject and body. Required CI and the [branch updater](docs/distribution.mara.md#update-reviewed-branches) merge it.

- Leave updates from `main` to the updater. A clean update restarts neither the local checks nor the review.
- Disable auto-merge before you push an edit, and when required checks fail or the branch conflicts. After an edit, repeat steps 2 to 4 for the new head.
- A pull request that changes only `.zban/` runs `zban check` in place of the local checks. It needs review only when it adds an issue or changes the scope of one.
- After your pull request merges, run `scripts/refresh-coverage-baseline.sh`. It collects the [coverage baseline](docs/distribution.mara.md#select-tests-locally) in the main checkout when that is stale, and does nothing otherwise.
- Never bypass required checks.

## Writing

Keep README within 60 lines and AGENTS.md within 120 lines outside the managed Nx block.

## Nx

The block below names an Nx MCP server and `nx_docs`; neither is configured here.

<!-- nx configuration start-->
<!-- Leave the start & end comments to automatically receive updates. -->

# General Guidelines for working with Nx

- For navigating/exploring the workspace, invoke the `nx-workspace` skill first - it has patterns for querying projects, targets, and dependencies
- When running tasks (for example build, lint, test, e2e, etc.), always prefer running the task through `nx` (i.e. `nx run`, `nx run-many`, `nx affected`) instead of using the underlying tooling directly
- Prefix nx commands with the workspace's package manager (e.g., `pnpm nx build`, `npm exec nx test`) - avoids using globally installed CLI
- You have access to the Nx MCP server and its tools, use them to help the user
- For Nx plugin best practices, check `node_modules/@nx/<plugin>/PLUGIN.md`. Not all plugins have this file - proceed without it if unavailable.
- NEVER guess CLI flags - always check nx_docs or `--help` first when unsure

## Scaffolding & Generators

- For scaffolding tasks (creating apps, libs, project structure, setup), ALWAYS invoke the `nx-generate` skill FIRST before exploring or calling MCP tools

## When to use nx_docs

- USE for: advanced config options, unfamiliar flags, migration guides, plugin configuration, edge cases
- DON'T USE for: basic generator syntax (`nx g @nx/react:app`), standard commands, things you already know
- The `nx-generate` skill handles generator discovery internally - don't call nx_docs just to look up generator syntax

<!-- nx configuration end-->
