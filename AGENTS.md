# AGENTS.md

## Project

Mara keeps goals, requirements, decisions and risks in Markdown and checks their links to each other, to code and to tests. The Rust workspace is in `crates/`, the npm and browser packages are in `packages/`, Soufflé's build scripts are in `souffle/`, a port to Blood is under way in `blood/`, and `dev` runs every build and check. `docs/` specifies the behavior and zban tracks the work in `.zban/`.

## Commands

`dev` runs the commands of [dev.toml](dev.toml) ([ADR-DEV-COMMANDS](docs/decisions.mara.md#01MAVE7890ZSQFAGAFHH5EFQDG)). `dev list` prints them, and each must exit 0. Add a command there with `/set-up-project-commands`. Where `dev` is missing, run the commands of `dev.toml` directly with its `[env]`. Durations are on a 32-thread machine with warm builds.

Build with `dev build`, which writes `target/debug/mara`. Run one Rust suite with `dev test --project crates -- --test <suite>` (which first prepares Soufflé, the addon and the browser package), or one npm test file with `dev test --project packages/mara-npm -- tests/<file>.test.ts`.

| Command | Tools and environment | Duration | Tests run | Report format and path if any |
| --- | --- | --- | --- | --- |
| `dev test` | The full suites of every project. | 45 to 60 s | 1,107 nextest and 220 Vitest cases. The ignored `_64x` tests stay out. | JUnit in `target/nextest/default/junit.xml`, and Vitest JSON in `target/vitest/mara-npm.json`. |
| `dev test --changed --variant affected` | The tests that a change since `origin/main` can affect. `--base <ref>` changes the base for `dev`'s project selection; inside `crates/`, `cargo-affected` ignores `--base` and `DEV_BASE` and diffs against [the baseline](docs/distribution.mara.md#select-tests-locally). Needs cargo-affected and a baseline. | 28 to 88 s | 102 of `mara`'s 812 nextest cases for a narrow edit, and about 570 for one that most tests reach, by [coverage](docs/distribution.mara.md#select-tests-locally). Whole suites without a baseline. Never stands for `dev test`. | Those of `dev test`, for the suites that ran. |
| `dev evidence` | `dev test`, then its reports as Mara evidence of the candidate. | `dev test` and 26 s | Those of `dev test`, or of the projects you name. | Rows of the result views as JSON in `target/evidence/`, [combined from those of `dev test`](docs/distribution.mara.md#combine-the-local-test-reports). |
| `dev check` | Formatting, lint and types. | 17 s | None. | None. |
| `dev verify unicode [SEED]` | Rust and Unicode 18 compared with native Blood and WebAssembly. Needs Blood, Clang, `wasm-ld`, Git and Cargo. The first run downloads six Unicode files. Not part of `dev checks`. | 20 s | 33 checks including every Unicode scalar value in context. | Rows in `target/verify/unicode.json`. |
| `dev verify markdown [SEED [COUNT]]` | How the port reads Markdown, native and as WebAssembly, compared with pulldown-cmark and `document.rs`. Needs Blood, Clang, `wasm-ld` and Cargo. Not part of `dev checks`. | 40 s | 42 checks: 212,890 documents, 200,000 of them generated, 16 planted faults and 4 that only cost time. | Rows in `target/verify/markdown.json`. |
| `dev verify toml [SEED [COUNT]]` | The configuration, schema, include patterns and repository URLs as Blood and Rust read them, native and as WebAssembly, with seeded faults. Needs Blood, Clang, `wasm-ld`, Git and Cargo. Not part of `dev checks`. | 50 s | 53 checks on about 70,000 records, by default. | Rows in `target/verify/toml.json`. |
| `dev verify cli [CANDIDATE]` | A `mara` executable, by default `target/debug/mara`, [compared with the pinned release](docs/distribution.mara.md#check-a-port) on the same projects. The first run downloads the release. Not part of `dev checks`. | 20 s | 322 cases of `reference/cases.mjs`. | Rows as JSON in `target/verify/cli.json`. |
| `dev verify digest [SEED]` | Digests, keys and every real pin as Blood and Rust compute them, native and as WebAssembly, with seeded faults. Needs Blood, Clang, `wasm-ld`, Git history and Cargo. Not part of `dev checks`. | 30 s | 100 checks on about 20,000 records. | Rows in `target/verify/digest.json`. |
| `dev verify blood` | The Blood workspace on disposable copies: pinned compiler and packages, cold and warm stores, builds at once, the version, shipped texts and no test hook in the release program. Needs Blood, Node.js and the Rust build. The first run downloads one package. Not part of `dev checks`. | 10 s | 99 checks, including missing inputs and extra files. | Rows as JSON in `target/verify/blood.json`. |
| `dev verify engine` | The engine of the port on disposable copies: what it and its dependencies reach, WebAssembly imports, names that diagnostics retain, and scaling. Needs Blood, Clang, glibc and `wasm-ld`. Not part of `dev checks`. | 20 s | 78 checks, including controls that must fail. | Rows in `target/verify/blood-engine.json` and the reachable code in `target/verify/blood-engine-reach.json`. |
| `dev verify json [MARA]` | The JSON reader of the port, natively and as WebAssembly, beside the serde_json of `Cargo.lock`, on generated inputs and the messages of `MARA`, by default `target/debug/mara`. Needs Blood, Clang with a WebAssembly linker, Python 3 and the full Git history. `-- --growth` instead counts instructions as documents double, and needs `perf`. Not part of `dev checks`. | 60 s, or 13 s with `--growth` | 21 checks on 26,202 inputs, with controls that must differ or lose replies, or 7 with `--growth`. | Rows as JSON in `target/verify/json.json` or `json-growth.json`. |
| `dev verify writes` | The order of the write procedure, checked with TLA+. Needs Java. Not part of `dev checks`. | 2 s | 828 states, and four broken variants that must fail. | None. |
| `dev benchmark cli [NAME=PATH...]` | The time and memory of the release build, [beside other executables](docs/performance.mara.md#compare-executables) that must first give the same answers. Needs Hyperfine 2. Runs alone. Not part of `dev checks`. | 50 s with one other executable | None. | None. Markdown tables go to the terminal. |
| `dev benchmark addon [NAME=PATH...]`, `dev benchmark browser [NAME=PATH...]` | The same for the [Node addon and the browser module](docs/performance.mara.md#compare-addons-and-browser-modules), without Hyperfine. Run alone. Not part of `dev checks`. | 60 s each with one other build | None. | None. Markdown tables go to the terminal. |
| `dev check --root --variant assumptions` | `mara project validate` on a fresh build, and `zban check` (shorthand: `dev assumptions`). | 16 s | None. | None. |
| `dev blood build`, `dev blood release`, `dev blood test`, `dev blood check` | The port in `blood/`, through [scripts/blood](scripts/blood), which needs Blood 0.0.25, Clang and Node.js. The first two write `target/blood/debug/mara`, with the test hooks, and `target/blood/release/mara`. Not part of `dev checks`. | 1 s each | The tests in `blood/`. One file: `dev blood test mara/hooks_tests.blood`. | None. `scripts/blood --json test` prints JSON. |

- `dev checks` runs `dev test`, `dev check` and `dev assumptions` before submission (about 50 s warm). Leave `NEXTEST_PROFILE` unset. Run `dev setup` once in a fresh worktree that T3 Code did not set up.
- `dev doctor` checks the tools. After `dev setup`, run it as `PATH="$PWD/node_modules/.bin:$PATH" dev doctor`, because `dev-npm` is installed there. It also needs [`emcc`](docs/distribution.mara.md#build-soufflé), which the other commands need only on a cache miss.
- When you begin an issue, start `scripts/refresh-coverage-baseline.sh` in the background. Merges from other machines leave this machine's main checkout stale. When that is current, it only pulls `main`.
- A new machine needs the [test dependencies](docs/distribution.mara.md#continuous-integration). Cache the grammars with `mara code add rust`, then the same with `typescript`.
- The checks copy Soufflé and its WebAssembly module from a [per-user cache](docs/distribution.mara.md#build-soufflé). Only a cache miss needs the Emscripten SDK, installed outside the checkout.
- `dev` queues its tasks itself (`~/.config/dev/config.toml`), so never put `berth` before it. `dev setup` does not queue, so it can build Soufflé beside a performance run when the per-user cache misses. `dev` ignores `.berth.toml`; for commands that you run directly, the Berth hooks apply [the checkout rules](.berth.toml).

## Verification

- For changed paths, `mara query view affected-tests --input path=<path>` lists the test files that carry `@mara verifies <ID>` for the contracts of those paths.
- For changes to performance-sensitive code, run `dev checks --variant performance`, which waits to run alone. It adds both `wasm32` checks and `mara`'s release `performance` suite, which writes its JUnit report to `target/nextest/default/junit.xml`. Required CI otherwise covers them ([ADR-CI-CHECKS](docs/decisions.mara.md#01M82C8WTKTJW5PRD24K1XRBES)).
- To see a change work as a user does, drive `mara` with [verify-mara](.agents/skills/verify-mara/SKILL.md).
- For a change to `crates/mara/src/write.rs` or the order of an edit's files, follow [verify-writes](.agents/skills/verify-writes/SKILL.md).
- To test a port, set `MARA_BIN` for the suites, and `MARA_NODE_ADDON` and `MARA_BROWSER_MODULE` for `hosts`, and pass the executable to `dev verify cli` ([Check a port](docs/distribution.mara.md#check-a-port)).
- To see what the tests prove for a candidate, run `dev evidence`. Read other reports with [`mara results read`](docs/results.mara.md).

## Work & intent tracking

### Issues (`zban`)

- Use `$increment` for each issue, from grounding through merge. This file gives it the commands, the hand-in rules and what only this repository requires. Where the two differ, this file wins.
- Use the zban MCP tools if loaded, otherwise the CLI. Before closing an issue, append the proof command, its verdict and the approaches you ruled out. File deferred work with `discovered_from`.
- Each issue has one outcome and names the Mara IDs it implements. A decision made while working goes into a Mara document, not only into an issue.
- Get maintainer approval for changes to user-visible behavior, persisted formats, scope, Accepted items, data safety or security requirements. File the question and your recommendation in an issue tagged `maintainer` that blocks yours, return yours to `todo` and continue with other work.
- Skip issues tagged `maintainer` or `deferred`.

### Intent & enforcement (`.mara/`)

- Read and change `docs/` with the installed Mara: its MCP tools, or the `mara` CLI where a skill names a command. When your change to the rules, schema or engine makes the installed release disagree, `dev assumptions` decides, because it builds `mara` from your worktree.
- Ground before editing: `mara query view file-grounding --input path=<file-or-dir/>` for a path, or `mara query view grounding --id <ID>` for a requirement or decision. Read each item with `mara get <ID>`. If a path returns nothing, widen to its parent directory, then use `mara search`.
- Write a new goal, requirement or decision before its production code. Keep a requirement, and a decision with `Enforcement`, Draft until its checks land, then accept it. An Accepted item that you change stays Accepted.
- Start at [the docs index](docs/index.mara.md). Keep durable knowledge in `docs/**/*.mara.md` and list each page in the index. README, AGENTS.md and issues link to it.
- Keep unresolved matters as bullets under `## Open questions` on the topic page. Remove the bullet when you settle it.
- This repository uses [lean](docs/project.mara.md#ground-a-change-in-a-lean-project). Keep the [schema](.mara/schema.toml), rules and [configuration](.mara/config.toml) aligned with the shipped lean template except for the configured code languages.
- Mark an implementation boundary with `@mara implements`, a type, lint or CI guard with `@mara enforces` and a test with `@mara verifies`. Never strip a marker. Markers count only in comments of [indexed files](docs/code.mara.md#index-code-comments): `crates/**/*.rs`, `packages/mara-npm/tests/**/*.ts`, `reference/*.mjs` and `.agents/skills/**/*.tla`.
- Each accepted requirement, and each accepted decision with `Enforcement`, needs a `verifies` or `enforces` marker. An `implements` marker proves nothing. Report missing proof to the maintainer. Never lower acceptance or invent a waiver.
- Before committing, run `project fix`, `schema validate` and `project validate`. Inspect `query view enforcement-map` for missing or unavailable checks.

## Git & hand-in

- Commit style: Conventional Commits without scopes, `<type>: <description>`, with `!` for a breaking change. Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- Commit a completed, verified change as one logical commit. Stage only intended files, and include the zban issue files the change touches.
- Never amend, force-push or push to `main`. Never bypass required checks.
- Only the [release workflow](docs/distribution.mara.md#release-workflow) tags a version. An agent starts that workflow only as a dry run.
- Default hand-in: a pull request to `main` that merges by squash auto-merge. You may push your issue branch, open its pull request and enable squash auto-merge without asking. Follow each pull request through merge.

1. Cut one branch and worktree per zban issue from `origin/main`. Set the issue `in-progress` in the first commit.
2. When `dev checks` passes, push and open a pull request to `main` from [the template](.github/pull_request_template.md). Give it a title that follows the commit rules. Write each paragraph of the description on one line and complete the `Refs:` footer with the issue ID.
3. Get an independent review of the pushed head. Review against the issue, the Mara items it names and the real workflow. Report only defects with a concrete impact.
4. When the review clears the change, enable squash auto-merge with the title and description as the commit subject and body. GitHub merges it when required CI passes, even if the branch is [behind `main`](docs/distribution.mara.md#merge-without-the-latest-main).

- Review: every pushed head gets an independent review, as in step 3. Exempt: a pull request that changes only `.zban/`, unless it adds an issue or changes the scope of one. Every pull request that changes only `.zban/`, reviewed or not, runs `zban check` in place of the local checks.
- Sensitive paths, where any change gets `thermo-nuclear-review`: `.github/workflows/`, `.github/scripts/`, `packages/mara-npm/{bin,lib,scripts}/`, `crates/mara/src/write.rs`, `crates/mara/src/rules/sandbox*` and `crates/mara/src/grammar*`.
- Merge `main` into your branch only to resolve a conflict or to use a change from it. A clean update restarts neither the local checks nor the review.
- Disable auto-merge before you push an edit, and when required checks fail or the branch conflicts. After an edit, repeat steps 2 to 4 for the new head.
- After your pull request merges, follow the CI run of its commit on `main`. If it fails, fix or revert the cause through a pull request before you start other work.
- Then start `scripts/refresh-coverage-baseline.sh` in the background, and check its result when it ends. It collects the [coverage baseline](docs/distribution.mara.md#select-tests-locally) in the main checkout when that is stale, and does nothing otherwise.
- Temporary files: never hard-code `/tmp`. Use `$TMPDIR` when it is writable and disk-backed, otherwise `$HOME/.tmp` with mode `0700`. Create scratch directories with `mktemp -d "$TMPDIR/agent.XXXXXXXX"`, prefer `$XDG_RUNTIME_DIR` for Unix sockets and remove your own files when done.

## Delegation

Defaults for the children that this project's threads start, under the names `orchestrator_capabilities` lists. A model or reasoning level named in the request overrides them. Keep three different models in the reviewer, second opinion and fallback rows, and different vendors in the first two.

| Child | Provider and model | Reasoning level |
| --- | --- | --- |
| Worker | Claude `claude-opus-5-6` | `medium` |
| Reviewer | Codex `gpt-6.3-astra` | `high` |
| Explorer (read-only) | Claude `claude-sonnet-5-6` | `low` |
| Second opinion or judge | Antigravity `gemini-4-neon` | `high` |
| Fallback | Claude `claude-fable-5-2` | `medium` |

## Repo invariants & sharp edges

- The engine crate does no I/O and builds for `wasm32` ([engine](docs/engine.mara.md)).
- Every new operation ships with its work-counter and scaling tests ([performance](docs/performance.mara.md#measure-work-and-scaling)). Name CPU scaling tests with the suffix `_growth_per_doubling`.
- Tests run in disposable projects in temporary directories, with their own configuration and Git state. They never touch the checkout, global configuration or a daemon they did not start.
- A failure preserves user data and reports a diagnostic the user can act on.
- Every persisted or public format has its own version, starting at 1.
- `SCANNER_VERSION` rises by one only while it still equals that of the last stable release ([ADR-SCANNER-VERSION](docs/comparison.mara.md#01MAP8S3DJWQCKG6EYKYK39CPM)).
- A new code language adds [its catalog entry, queries and table rows](docs/code.mara.md#add-a-built-in-language).
- Code that suites of `mara` share goes in `crates/mara/tests/support/`, and each suite includes it by path. CI derives [suite selection](docs/distribution.mara.md#continuous-integration) from those includes ([ADR-TEST-SUPPORT-MODULES](docs/decisions.mara.md#01MAQ6TEC3K0DJX05RZMZB11DF)).
- A new test runner adds [its table entry, tests and documentation](docs/results.mara.md#add-a-runner).
- Keep README within 60 lines and AGENTS.md within 120 lines.
