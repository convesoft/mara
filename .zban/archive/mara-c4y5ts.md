---
title: Review the decisions made in the Nx workspace epic
status: done
type: task
tags:
  - maintainer
blocked_by:
  - mara-1fab1q
created_at: 2026-11-21T23:23:39Z
closed_at: 2026-12-15T13:13:16Z
---

Goal: the maintainer reviews what the orchestrator and the workers decided on their own in the Nx workspace epic (mara-1fab1q).

Context: AGENTS.md (Deciding during the rewrite). When the epic closes, the orchestrator appends the `## Decisions made` list of each of its issues below. This issue blocks the release workflow, not the next slice. No worker starts it.

- [x] Every listed decision accepted, or overturned by a follow-up issue

## Decided by the maintainer

- 2026-11-21: the repository moves to Nx with `@convesoft/nx-rust` before the alpha.6 slice starts, as a small epic.
- 2026-11-21: until the package is on npm, the plugin is used from the maintainer's local nx-rust checkout, by path (chosen over a vendored tarball, a GitHub pre-release and waiting for npm), and on 2026-11-22: from its TypeScript source, without a build. It works on this machine only.
- 2026-11-21: what the plugin does not handle is a custom Nx target (one that calls `zban`, for example), and `package.json` scripts combine the usual checks.
- 2026-11-22: the workspace files are copied from Nx's TypeScript preset, generated in a temporary directory, so that they agree with what Nx generates and hold what the alpha.6 packages need; the generator never runs inside the checkout.
- 2026-11-22: of the generator's agent files, the repository takes the Nx skills it will use and the managed Nx block of `AGENTS.md`; the size rule of `AGENTS.md` does not count that block. The linter and the formatter of the JS side are oxlint and oxfmt.
- 2026-11-22: a last issue of the epic (mara-mrmg89) switches to the published package.
- 2026-11-22 (mara-tt31bp): loaded from its TypeScript source, nx-rust runs no `test` and restores no `build` from the cache, because it starts two helper scripts that exist only in a build. The repository waits for the npm release and takes the plugin from there (chosen over linking to a build of the plugin and over fixing the plugin for source loading). This replaces the decision to load from source; mara-a4ga3m does mara-mrmg89 in the same change, and nothing of the epic or of alpha.6 starts until the package is published.
- 2026-11-22: the maintainer published `@convesoft/nx-rust@1.0.0-rc.1` (dist-tag `next`; `latest` is still the `0.0.0` placeholder) as the release to use. The repository pins that exact version (integrated with mara-a4ga3m and mara-mrmg89).
- 2026-11-22: the local checks run only through Nx (`pnpm run checks`); AGENTS.md drops the list of cargo commands, because they duplicate what the targets run (mara-cdwtfm). This settles the provisional decision of 2026-11-21 that kept them beside the targets as the fallback.
- 2026-11-22: the maintainer published `@convesoft/nx-rust@1.0.0-rc.2`, which fixes what this epic reported about rc.1 and ships its documentation in the package, and said to switch to it. The pin and the release-age exemption move to that exact version, and the workarounds it makes unnecessary go (mara-788vbe).

## Decided by the orchestrator

One line per decision made on the maintainer's behalf: what was decided, what it rests on, how to undo it. "Provisional" marks a decision that is the maintainer's to confirm and stands until they answer.

- 2026-11-21: the Nx targets were added beside the cargo commands, which stayed in AGENTS.md as what the targets run and as the fallback, and the orchestrator's gate ran the checks both ways until the runs had shown the same results. Settled by the maintainer on 2026-11-22 (above): through Nx only.
- 2026-11-21, provisional: worktrees do not share an Nx cache, so the orchestrator's gate executes its checks itself and restores nothing a worker produced. Rests on the gate being an independent check (the orchestrator's rules). Undo: one cache directory for all worktrees.

- 2026-11-22: `lint` denies warnings through `CARGO_ENCODED_RUSTFLAGS=-Dwarnings` in `.env.lint`, with two accepted limits: a caller's `RUSTFLAGS` does not reach `lint`, and a caller's own `CARGO_ENCODED_RUSTFLAGS` replaces the denial. Rests on the plugin always passing `--message-format=json`, under which cargo ignores `build.warnings`, and on the cargo clippy command staying beside the target; ADR-NX-RUST-TASKS states both limits. Undo: a plugin option for extra clippy arguments, once nx-rust has one.
- 2026-11-22: `pnpm-workspace.yaml` exempts exactly `@convesoft/nx-rust@1.0.0-rc.1` from pnpm's minimum release age, without which the frozen install fails while the release is new. Rests on the maintainer having published that version. Undo: remove the entry once the release is older than pnpm's limit, or when the pin moves to `1.0.0` (ADR-NX-RUST-TASKS says so).
- 2026-11-22: Nx 24.0.6 keeps the cache of every checkout of one repository in one per-user folder by default, so `nx.json` sets the cache directory inside the checkout. Rests on the provisional decision above that worktrees share no cache, which only the maintainer changes. Undo: remove `cacheDirectory`.
- 2026-11-22: three findings of the review of mara-a4ga3m are not fixed here, because the plugin decides them and this repository uses none of the settings: an edit to the file `CLIPPY_CONF_DIR` selects, to a per-user Rustfmt configuration, or to Cargo configuration outside the repository restores the old result. Reported to the maintainer for nx-rust (archived mara-tt31bp); ADR-NX-RUST-TASKS says in one sentence that configuration outside the repository is not in the keys. Undo: declare them as `runtimeInputs` here.
- 2026-11-22: tools on `PATH` that the tests start (`tar`, `cc`, `mkfifo`, `git`) and local Git archive attributes are not in the key of `mara:test`; backlog mara-5c83v4. Rests on the finding being exotic on this project's machines.
- 2026-11-22: three cache gaps that the review of mara-jmt2hr found are not fixed, as exotic for this repository: the `hold` file that a grammar test hook reads, `zban`'s lookup in parent folders when a checkout has no `.zban/config.toml`, and a `.nxignore` that would hide files from Nx but not from the checks. Rests on no realistic setup reaching them. Undo: declare them as inputs of `mara:validate` and `zban-check`.
- 2026-11-22: with `CARGO_TARGET_DIR` set to another folder, `build-souffle.sh`, the binary and the Nx keys disagree on where Soufflé is; backlog mara-6z7bjs. Rests on the behaviour being older than this epic and the default setup working.
- 2026-11-22: the gate ran the checks both ways on mara-a4ga3m and mara-jmt2hr and got the same results each time (855 passed, 0 failed, 16 ignored; validation 0 errors, 1 warning). From mara-cdwtfm on it runs them through Nx only, on an empty private cache.
- 2026-11-22: with nx-rust 1.0.0-rc.2 the performance test is the configuration `performance` of `mara:test` (the maintainer: the plugin's `test` option), and the three properties the ADR gave the timing test are kept by the `checks` script, not by the target: it runs as the last `nx` command with `--skip-nx-cache`. Run by hand without that flag, Nx caches it like any configuration of `test`. Rests on a configuration being unable to set `cache` or `parallelism`, and on the maintainer's "ok" to this form. Undo: a `targetDefaults` entry or a hand-written target (mara-788vbe).
- 2026-11-22: the earlier lines about `CARGO_ENCODED_RUSTFLAGS` and the rc.1 release-age exemption are superseded by mara-788vbe: `.env.lint` sets `CARGO_BUILD_WARNINGS=deny`, which rc.2 applies and keys, and `pnpm-workspace.yaml` exempts exactly `1.0.0-rc.2`. Only `lint` denies warnings, as before; a `build.warnings` in a `.cargo/config.toml` was left out because it would also fail other cargo commands. Undo: the previous variable.
- 2026-11-22: the review of mara-788vbe found that a hand-run, cached `mara:test:performance` does not key a `souffle` placed beside the `mara` executable. Not fixed: it is the gap of backlog mara-6z7bjs, exotic in a development checkout, and `checks` skips the cache. A root `rustfmt.toml` against per-user Rustfmt configuration is backlog mara-c9kja2.

## Decisions made by the workers

### mara-a4ga3m (Initialize the Nx workspace with nx-rust)

- Inputs that only `mara`'s tests read are inputs of its `test` target, not `envInputs` or `runtimeInputs`, so `build`, `check` and `lint` do not run again for them. Files read by `include_str!` are `fileInputs`.
- No target validates the repository's own project, so the per-user grammar is no input (that check becomes a target in mara-jmt2hr).
- `lint` denies warnings through `CARGO_ENCODED_RUSTFLAGS=-Dwarnings` in `.env.lint`. Cargo ignores `build.warnings` under nx-rust's `--message-format=json`, and Nx does not set `.env.lint`'s `RUSTFLAGS` over a caller's value. The limit: during `lint` a caller's `RUSTFLAGS` is not applied, and a caller's `CARGO_ENCODED_RUSTFLAGS` replaces the denial.
- The Soufflé input follows `CARGO_TARGET_DIR`, not a target directory set only in Cargo configuration.
- `nx.json` sets `cacheDirectory`, so worktrees share no Nx results.
- The plugin runs in locked mode.
- oxfmt skips `docs/`, `.mara/`, `.zban/`, `crates/`, `.agents/` and `.claude/`.
- Nx and its plugins are pinned at 24.0.6. The root package is `@convesoft/mara-source`, with no `version` field.
- `pnpm-workspace.yaml` allows the build script of `nx` and not that of `@swc/core`. It also exempts `@convesoft/nx-rust@1.0.0-rc.1` from pnpm's minimum release age.
- The skills live in `.agents/skills`, with `.claude/skills` linking to it.
- Rejected along the way: loading nx-rust from its TypeScript source (no `test`, no cached `build`), `RUSTFLAGS` in `.env.lint`, and `build.warnings`.

### mara-mrmg89 (Switch nx-rust to its npm release)

- Exempt exactly `@convesoft/nx-rust@1.0.0-rc.1` from pnpm's minimum release age, as pnpm itself wrote it. The exemption can go once the release is older than the limit.

### mara-jmt2hr (Every local check is an Nx target)

- The extra targets live in Nx metadata of the manifests. `validate` and `test-performance` are on `mara`. `souffle` and `zban-check` are on the workspace project, in `[workspace.metadata.nx.project.targets]` of the root `Cargo.toml`. Rejected: a root `project.json`, which Nx would merge into that project and whose name would rename it.
- `souffle` is not cached. What it builds depends on the host's C++ toolchain and a download, and with the binary present it only checks it, in about a second. Rejected: caching it keyed on the script and the tool versions.
- `test-performance` is not cached, because a restored timing measures nothing, and it has `parallelism = false`.
- The `wasm32` build is a configuration of the inferred `build`, so it keeps the plugin's keys. `checks` runs it as a second `nx` command, because `run-many -c` applies a configuration to every project it selects. Rejected: an extra target with its own command, which would have to repeat the plugin's inputs.
- `validate` keeps the local check's `cargo run` command and has the outputs of `mara:build` and `souffle` in its key.
- The fast subset leaves out the performance test and the `wasm32` build.
- The scripts pass `--output-style=static`. Rejected: the default output style, which printed no task logs when stdout was not a terminal.
- `validate`'s key holds the run-stage inputs of `cargo run`, declared one by one. Nx has no input that names another target's inputs, and the plugin's named input `default` for `mara` holds only the crate's files, so neither covers the toolchain or the `CARGO_*` variables. Configuration outside the repository stays the documented limit.
- `validate` keys every file under `crates/`. Files that git ignores are left out of the key, as Mara itself leaves out ignored directories before it looks for a nested project.

### mara-788vbe (Move the nx-rust pin to 1.0.0-rc.2)

- `lint` denies warnings through `CARGO_BUILD_WARNINGS=deny` in `.env.lint` (ADR-NX-RUST-TASKS).
- `mara:validate` keeps naming the Cargo configuration, the toolchain file and the `CARGO_TARGET_*` variables, because rc.2 gives extra targets none of the inferred inputs (ADR-NX-RUST-TASKS).
- `checks` runs `mara:test:performance` as its last command; run by hand without `--skip-nx-cache`, Nx caches it like any configuration of `test` (ADR-NX-RUST-TASKS).
- No root `rustfmt.toml` in this change; filed as mara-c9kja2 for the maintainer.

## Decisions made

The orchestrator accepted the current Nx setup under delegated maintainer authority for 0.4.0. This technical review covers all 48 bullets above, numbered from 1 within each section. No reversal is needed. The current ADR-NX-RUST-TASKS states the policy. The detailed commands and keys below come from the manifests and resolved Nx targets.

### Maintainer list

- 1, 3–5 — Accepted. The Nx epic closed in d279481 before the alpha.6 browser work in 55ef005. mara-a4ga3m records generating the TypeScript preset outside the checkout. Commit 7b758dd imported the configs, selected skills and managed `AGENTS.md` block excluded from the line limit, and added oxlint and oxfmt. The Cargo manifests add checks such as `zban-check` to the inferred projects, and `package.json` combines them.
- 2, 6–8, 10 — Accepted the published package. Loading TypeScript by path broke tests and build restoration because `test-runner.js` and `print-artifact-folders.js` were absent (mara-tt31bp). Waiting for npm folded mara-mrmg89 into 7b758dd at rc.1. Commit 1cd250c superseded that pin with 1.0.0-rc.2. The frozen install supplied both helpers and the plugin docs.
- 9 — Accepted. Commit 02a5610 removed the duplicate Cargo checklist. `AGENTS.md` names the two Nx scripts.

### Orchestrator list

- 1, 10 — Accepted Nx alone after parity. The 855 passes, 16 ignored and one validation warning belong to the historical comparison in mara-1fab1q and mara-cdwtfm.
- 2, 5 — Confirmed the provisional isolation choice. `nx.json` puts results under each checkout's ignored `.nx/cache`, allowing independent runs and reuse within one checkout.
- 3–4, 12 — Superseded the encoded Rust flags and rc.1 release-age exception. Accepted the rc.2 replacements below.
- 6–7, 13 (Rustfmt) — Accepted the remaining limits. rc.2 closed the Clippy gap. Changing a threshold from 4 to 5 in a temporary `CLIPPY_CONF_DIR/clippy.toml` changed the resolved lint input at the same path and size. External Cargo and Rustfmt files remain outside the keys. The conversion and sandbox tests invoke git, tar and cc, and `mara-in-process` uses `mkfifo`. Test keys omit those tool identities and local Git archive attributes.
- 8 — Accepted the exclusions. The grammar stall hook checks an external `hold` file only when enabled. The keys cover the hook variables alone. The checkout has `.zban/config.toml` and no `.nxignore`, so parent lookup and hidden inputs do not arise here.
- 9, 13 (Soufflé) — Accepted the default `target/` layout. See mara-6z7bjs below for redirected paths and sibling executables, including cached manual performance runs.
- 11 — Accepted isolation in the full script. The configuration itself allows caching and parallel tasks, as the resolved `mara:test` target shows.

### mara-a4ga3m

- 1–2 — Accepted target-specific inputs. The resolved test key adds hooks, browser artifacts, Soufflé and the v0.3.0 tree. The build, check and lint keys omit the test hooks. Commit 5287fe6 removed the old `fileInputs` for pages read by `include_str!`. Commit 61a51d4 left `docs-checks` testing templates. Adding `mara:validate` superseded the grammar omission.
- 3–6, 11 — Retained locked mode and checkout-local caching in `nx.json` and the Soufflé key described below. The source loader, `RUSTFLAGS` and `CARGO_ENCODED_RUSTFLAGS` workarounds are obsolete. A workspace `build.warnings` setting would also affect other commands.
- 7–10 — Accepted. `.oxfmtrc.json` excludes docs, .mara, `.zban`, crates, .agents and .claude. The private unversioned `@convesoft/mara-source` pins nx, `@nx/js` and `@nx/oxlint` at 24.0.6. `pnpm-workspace.yaml` allows the build script for nx and disables it for `@swc/core`. See mara-mrmg89 for the superseded rc.1 exemption. `.claude/skills` links to `.agents/skills`.

### mara-mrmg89

- 1 — Superseded. The only nx-rust `minimumReleaseAgeExclude` entry matches the exact rc.2 lockfile pin. Separate zban exemptions remain.

### mara-jmt2hr

- 1–2 — Accepted Cargo metadata without a root `project.json`. Nx resolves `cargo-workspace:zban-check` against `.zban` and the selected zban version and launcher hash. Both Soufflé targets run uncached to build or smoke-test host-dependent artifacts. Validation belongs to mara.
- 3–4, 6–7 — Replaced af4b4c1's uncached serial `test-performance` target with the configuration below. Both scripts select the full functional suites with `NX_RUST_TEST_MODE=full` and keep logs visible with `--output-style=static`. Fast omits only the separate `mara-engine:build:wasm32`, `mara-wasm:lint:wasm32` and release performance invocations. Separate wasm32 commands keep the inferred inputs and apply each configuration to one project.
- 5, 8–9 — Accepted. The resolved `mara:validate` runs `cargo run --locked --quiet --bin mara -- --no-daemon project validate` after `mara:build` and `cargo-workspace:souffle`. Its explicit inputs include all dependency outputs, docs, .mara, crates, the install verifier and ancestor controls, Cargo config, toolchain, `CARGO_TARGET_` variables, hooks and grammar hashes. Nx omits ignored files. The walk in `inputs.rs` skips ignored directories before checking nested projects.

### mara-788vbe

- 1–2 — Accepted. Only `.env.lint` sets `CARGO_BUILD_WARNINGS=deny`. The installed plugin’s `deniedWarnings` returned a denial with that file’s variables and none with the ordinary environment. Its `graph/inputs.js` keys the setting. The custom `nx:run-commands` validation target still needs its own inputs.
- 3 — Accepted. `mara:test:performance` selects the performance binary in the release profile and inherits test inputs and dependencies. The checks script runs it separately, last, with `--skip-nx-cache`. A direct invocation without that flag can replay a result.
- 4 — Retained the absence of a root `rustfmt.toml` pending mara-dt2aez.

### Existing deferred work

- mara-dt2aez absorbed cancelled mara-5c83v4, mara-c9kja2 and mara-s6dn0x. It covers PATH tools and Git attributes, Rustfmt isolation, whether to check JS formatting, and ignored or per-user nextest configuration. Its statement that `.config/nextest.toml` is absent predates b6b0cb2. Nx now keys that path, nextest's version and `NEXTEST_*` values. A user-config path alone does not hash its contents.
- mara-6z7bjs retains the output-directory mismatch. `build-souffle.sh` writes `target/souffle-2.5`, while test and validate hash mode and bytes under `CARGO_TARGET_DIR` or target, missing config-only redirection. `rules.rs` prefers an unkeyed sibling `souffle` before the executable-relative fallback. Browser copying and dispatcher packaging reject redirected output. Cancelled mara-qwj7c1 moved native packaging lookup, shared hook and Soufflé inputs and a narrower validation output glob here.

## Summary of Changes

Closed the delegated Nx review only. No conflict with ADR-NX-RUST-TASKS or release blocker surfaced in this review.

- Historical baseline on omahawk at 059822a passed the frozen install and both scripts.
- Independent run on omair from 059822a with only the tracker status changed, CPUs 4–7, nextest 0.9.152, NEXTEST_PROFILE unset, NX_DAEMON=false and NX_USE_LOCAL=true. The frozen install passed. Nx smoke-tested the reused native Soufflé and the WebAssembly module built with Emscripten 6.0.12 and Flex 2.6.4.
- The worktree CLI found nothing to fix. Schema and project validation each had zero errors and warnings. All 120 enforcement-map entries were accounted for, with no missing or unavailable checks. The accepted ADR has no enforcement obligation or enforcement links.
- `berth pnpm run checks:fast` passed with 0/30 cache hits, 828 nextest passes, 18 skipped and 110 npm passes.
- `berth --exclusive pnpm run checks` passed. The functional stage reused 26 of 30 tasks, both wasm32 commands passed and Nx reported the final performance cache skipped. All 34 selected tests passed, with 3 skipped.
- `zban check` passed. The release workflow still tracks separate release decisions and blockers.
