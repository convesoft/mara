# AGENTS.md

## Project state

- v0.4.0 is a rewrite from scratch. `docs/` specifies it and zban holds the work.
- The previous implementation is commit `d7f0e73`. Read it with `git show d7f0e73:<path>`. Carry over understanding, never text, and never modify it.
- In this repository, use the `mara` binary built in your worktree. `.mara/` can use features that the installed release lacks, and that release then fails its rules.

## Writing rules

- Keep only sentences that change what someone builds, tests, or decides. State each fact once and link to it elsewhere.
- Skip introductions, summaries, and restated headings. Use examples and tables for reader guidance. Keep each requirement to one testable obligation in one to three sentences. Record the choice and rejected alternatives in a decision.
- Keep README within 60 lines and AGENTS.md within 120 lines outside the managed Nx block.

## Mara documents

- Use the worktree binary for every operation. If your context lacks `# Mara workflow`, run `cargo run --quiet --bin mara -- prime` first. Run the operations below as `cargo run --quiet --bin mara -- --no-daemon <operation>`. Use it to read and change `docs/`.
- Start at [the docs index](docs/index.mara.md). Follow [item syntax](docs/format.mara.md), [identity and links](docs/identity.mara.md), and the `mara-docs-layout` skill. Keep durable knowledge in `docs/**/*.mara.md` and list the pages in the index. README, AGENTS.md, and issues link to it.
- This repository uses [lean](docs/project.mara.md#ground-a-change-in-a-lean-project). Keep the [schema](.mara/schema.toml), rules, and [configuration](.mara/config.toml) aligned with the shipped lean template except for the configured code languages. Use `schema list` and `schema get <name>` for the legal rows.
- Before editing indexed code, run `query view file-grounding --input path=<repo-relative-path>`. Follow `query view grounding --id <ID>` and `get <ID>` for each affected requirement or decision. If a file has no links, search by topic. Follow every cursor with `--cursor`.
- Keep durable goals, observable requirements, non-obvious decisions, and active risks. Use narrative for instructions. Keep unresolved matters as bullets under `## Open questions` on the topic page. Remove the bullet when you settle it.
- `Accepted` means decided. `Draft` marks a proposal or provisional number. Link only genuine relationships. Change the affected items, code, and checks together. Use `item move` to preserve MIDs and repair links.
- Mark implementation boundaries with `@mara implements <ID>`. Put `@mara verifies <ID>` on a behavioral test or `@mara enforces <ID>` on a structural check. Use one marker per comment line in an [indexed file](docs/code.mara.md#index-code-comments). The pinned grammars scan `crates/**/*.rs` and `packages/mara-npm/tests/**/*.ts` and recognize markers only in comments.
- Require proof for each accepted requirement and each accepted decision with `Enforcement`. Structural enforcement needs `enforces`. An implementation marker alone proves nothing. Leave the field off pure trade-off decisions.
- Report missing proof to the orchestrator. Never lower acceptance or invent a waiver. Only an approved, accepted risk with `Kind` set to `verification-gap` that `Threatens` the exact item and a separate accepted decision that `Accepts` the risk can waive a check.
- Run `project fix`, `schema validate`, and `project validate`. Inspect `query view enforcement-map` for missing or unavailable checks and `query execute enforcement-links --id <ID>` for the locations. Resolve errors and repeat the checks.
- Ask before changing user-visible behavior, persisted formats, data safety, or scope. Small reversible choices need no question. Until 0.4.0 ships, [Deciding during the rewrite](#deciding-during-the-rewrite) replaces this rule.

## Work tracking

- Work lives in zban issues under `.zban/`. `zban prime` prints the workflow; change issues only with `zban`.
- Use one epic per [release slice](docs/distribution.mara.md#packages). Each issue has one outcome and names the Mara IDs it implements.
- A decision made while working goes into a Mara document, not only into an issue.

## Deciding during the rewrite

One orchestrator starts a worker for each ready issue and integrates its branch.

- A worker decides what the docs leave open: follow the docs, then 0.3.0 where the capability is kept, then the simplest option. It writes the decision into the item it belongs to and lists it under `## Decisions made` when it closes the issue.
- A worker never decides alone to contradict an Accepted item, to add or drop a capability, or to loosen a requirement on data safety or security. It stops work on the issue and reports the question, with its recommended answer, to the orchestrator.
- The orchestrator files such a question as an issue tagged `maintainer` that blocks the original issue, sets that issue back to `todo` and continues with other ready issues. It stops only when none is ready.
- No worker starts an issue tagged `maintainer` or `deferred`.
- When a slice's epic closes, the orchestrator appends the `## Decisions made` lists of its issues to the slice's review issue. That issue blocks the release, not the next slice. An overturned decision becomes a new issue.
- A worker changes nothing outside its worktree and its temporary directories except for remote operations authorized by the integration rules below.

## Engineering

- Rust. Commit `Cargo.lock`, pin the toolchain, keep one workspace version.
- The engine crate does no I/O and builds for `wasm32` ([engine](docs/engine.mara.md)).
- Every new operation ships with its work-counter and scaling tests ([performance](docs/performance.mara.md#measure-work-and-scaling)).
- Take the shortest path to a working end-to-end slice. Add no abstraction, dependency or framework for a hypothetical need.
- Build no test framework, runner, generator, linter or build system that `docs/` does not specify, unless the maintainer approves it.
- A feature is done when the real workflow runs end to end. Mocks and isolated tests do not show that.
- Tests run in disposable projects in temporary directories, with their own configuration and Git state. They never touch the checkout, global configuration or a daemon they did not start.
- A failure preserves user data and reports a diagnostic the user can act on.
- Every persisted or public format has its own version, starting at 1.
- Stop when the issue's outcome works and its checks pass. File follow-up work in zban.

## Local checks

The local checks are `pnpm run checks`; while working, `pnpm run checks:fast` leaves out `mara:test:performance`, `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32`. Each check is an Nx target, and [ADR-NX-RUST-TASKS](docs/decisions.mara.md#01M8094G2DV9JZ35C8VRMFPWYV) records the task and cache policy. Run them from the repository root; each must exit 0.

- Once in a fresh worktree: `pnpm install --frozen-lockfile`. The checks [copy Soufflé and its WebAssembly module from a per-user cache](docs/distribution.mara.md#build-soufflé), or build them when it has no match.
- Only to build a module that the cache lacks: the Emscripten SDK of the version that `scripts/build-souffle-wasm.sh` pins, installed with emsdk outside the checkout (on this machine under `$TMPDIR`), with its `upstream/emscripten` on `PATH` while the module is built ([Soufflé builds](docs/distribution.mara.md#build-soufflé)).
- Once on each machine: `cargo run --quiet --bin mara -- --no-daemon code add rust`, then the same with `typescript`, because `mara:validate` needs this repository's pinned grammars and test queries in the per-user cache ([grammar assets](docs/code.mara.md#grammar-assets)).
- `rustup` installs the toolchain, components and target that `rust-toolchain.toml` pins.
- Once on each machine: `pnpm exec playwright install chromium`, the browser that the host tests drive ([host parity](docs/engine.mara.md#01M7BF6GXHZNABX9R7NKPNGJNM)), at the revision that the pinned Playwright names, into Playwright's per-user cache. They need Node 26.1.0 or later.
- Install cargo-nextest, at the version that [CI](docs/distribution.mara.md#continuous-integration) pins, before running the local checks.
- `mara-engine:build:wasm32` is an architecture check for [host parity](docs/engine.mara.md#01M7BF6GXHZNABX9R7NKPNGJNM); `mara:test:performance` times a release build for [scaling](docs/performance.mara.md#01M7BF6H3K1M4HMG6CW2B85VQK).
- Run Nx with `NX_DAEMON=false NX_USE_LOCAL=true` to use the worktree's Nx without a daemon. Berth hooks apply [the checkout rules](.berth.toml) automatically. Without hooks, use `berth --exclusive pnpm run checks` on shared machines so the performance test runs alone.
- Before submission, run the full `pnpm run checks` with `NEXTEST_PROFILE` unset. Both local scripts run full functional suites. [CI](docs/distribution.mara.md#continuous-integration) selects affected tests, lint, WebAssembly and optimized checks on PRs. Every push to `main` runs the full set. Keep external test inputs in Nx. Put direct library tests in `crates/mara-in-process/tests/library/`. Update [suite selection](.github/scripts/integration-scope.sh) when sharing CLI helpers across binaries. Name CPU scaling tests with the suffix `_growth_per_doubling` so they run locally and in the advisory nightly workflow. Nightly also runs the ignored `_64x` stress tests.

## Review

- Review against the issue, the Mara items it names and the real workflow.
- Report only defects with a concrete impact. Formatting and lint belong to the automated checks, not to review.

## Commits and releases

- Conventional Commits without scopes: `<type>: <description>`, with `!` for a breaking change. Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- Commit a completed, verified change as one logical commit unless told otherwise. Stage only intended files, and include the zban issue files the change touches.
- Never amend, rewrite history or push without authorization.
- Semantic Versioning. The alpha slices carry annotated `v0.4.0-alpha.N` tags. From `0.4.0-rc.1` on, only the release workflow tags a version, when it publishes it ([release workflow](docs/distribution.mara.md#release-workflow)); nobody tags by hand, and an agent starts that workflow only as a dry run.

### Pull requests

- One branch and worktree per zban issue, cut from `origin/main`. The worker sets its issue `in-progress` in the first commit of its branch.
- Before it opens its pull request, the worker merges `origin/main` into its branch, runs the [local checks](#local-checks) and pushes the branch. The worker is authorized to push its issue branch and open its pull request to `main`.
- The pull request follows [the template](.github/pull_request_template.md). Give it a title that follows the commit rules above. Write each paragraph of the description on one line and complete the `Refs:` footer with the issue ID.
- A worker never merges its own pull request, never force-pushes and never pushes to `main`.
- Only the orchestrator may enable [squash auto-merge and branch updates](docs/distribution.mara.md#update-reviewed-branches) after review. Workers leave auto-merge off.
- Only the orchestrator squash-merges pull requests to `main`, one at a time after the required checks pass. Use the pull request title as the squash commit subject and the description as its body. The orchestrator's tracker-only changes go through a pull request of their own that changes only `.zban/`.
- Nobody rewrites the history of `main`: `d7f0e73` and the alpha tags stay on it.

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
