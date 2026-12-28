# Decisions

To find the reason for a requirement, run `mara relation list <ID>` and follow `Justified by` to a decision. For example, `mara relation list REQ-AGENT-GUIDE` in this repository leads to the [choice of a built-in guide](#01M7BGRHX3NVNZS0NGQ0BKPSH1).

---

<a id="01M7BF6GTYJB4MCBXQSHWFXMYZ"></a>

## Write items as ordinary Markdown

| Type | Decision |
| --- | --- |
| ID | ADR-MARKDOWN-NATIVE-ITEMS |
| Status | Accepted |
| Justifies | [REQ-SOURCE-IS-PUBLISHED-FORM](format.mara.md#01M7BF6GYWE2DT7WSXQH2QPNPA) |

- **Decision** An item is an HTML anchor, an ATX heading and a GFM table.
- **Rejected** `:::mara` directive blocks. GitHub shows them as raw text, without highlighting, rendering or link navigation.

---

<a id="01M7BF6GVAEPTJR91QAR6QRW24"></a>

## Store the MID in an uppercase HTML anchor

| Type | Decision |
| --- | --- |
| ID | ADR-MID-IN-HTML-ANCHOR |
| Status | Accepted |
| Justifies | [REQ-STABLE-IDENTITY](identity.mara.md#01M7BF6H1AN6G9GP3DV62342WJ) |

- **Decision** `<a id="<MID>"></a>` is the only place a MID is stored; it is the identity and the link target at once.
- **Rejected** Heading slugs as link targets. They change with the title.
- **Rejected** Lowercase MIDs in anchors and links. GitHub already matches fragments case-insensitively.

---

<a id="01M7BF6GVK3EZ2G1CYXSEB9XC3"></a>

## Author typed relations only in the source item's table

| Type | Decision |
| --- | --- |
| ID | ADR-RELATIONS-ONLY-IN-TABLE |
| Status | Accepted |
| Justifies | [REQ-EDIT-RELATIONS](authoring/index.mara.md#01M7BF6GN8DJ66NPBMQK83H9PW) |

- **Decision** One row on the source item, under the forward relation name, holding a Markdown link.
- **Rejected** `[[ID]]` and `[[relation:target]]` syntax. It is not Markdown and does not navigate on GitHub.
- **Rejected** Rows under the inverse name on the target item. One edge would have two spellings.
- **Rejected** An inverse name in `relation add`, written as the forward row on the other item. The operation would edit an item it was not pointed at.

---

<a id="01M7CMW6Y0WFD4W6951906MXQY"></a>

## Keep configuration and schema as TOML files under `.mara/`

| Type | Decision |
| --- | --- |
| ID | ADR-TOML-PROJECT-FILES |
| Status | Accepted |
| Justifies | [REQ-ONE-PROJECT-PER-OPERATION](project.mara.md#01M7BF6H8ND7YSXFMWCM0KXAAY) |

- **Decision** `.mara/config.toml` and `.mara/schema.toml`, each with its own format version starting at 1.
- **Rejected** The 0.3.0 names, `.mara/project.toml` and `.mara/schema.yaml`. YAML needs a second parser, and the format versions would continue at 4.
- **Rejected** One `mara.toml` at the project root. A schema edit would change the configuration hash, and `project init` could not write the schema as its own file.

---

<a id="01M7BF6GWEX6QCDC1YGR54P23Z"></a>

## Distribute prebuilt binaries as npm packages

| Type | Decision |
| --- | --- |
| ID | ADR-SCRIPT-FREE-NPM-PACKAGES |
| Status | Accepted |
| Justifies | [REQ-RUN-WITHOUT-TOOLCHAIN](distribution.mara.md#01M7BF6GWPMWDV4VT1BA7NEZYN) |

- **Decision** A dispatcher package with one optional dependency per platform.
- **Rejected** An install-time downloader. It depends on lifecycle scripts, which restricted environments disable.

---

<a id="01M89A4Q1NR70THACM99Z09Z3W"></a>

## Carry the docs folder in the dispatcher package

| Type | Decision |
| --- | --- |
| ID | ADR-BUNDLED-DOCS |
| Status | Accepted |
| Enforcement | Behavioral |

- Ship the exact tracked docs of the packed commit in the dispatcher. Check the installed file set and contents against Git.
- A link to main can describe another version. Copying a working tree can ship local edits or follow symbolic links.

---

<a id="01M89SV8ET0DMQ7H24ZACSNK2X"></a>

## Ship the Node library and the browser workspace in the main package

| Type | Decision |
| --- | --- |
| ID | ADR-ONE-MAIN-PACKAGE |
| Status | Accepted |
| Justifies | [REQ-RUN-WITHOUT-TOOLCHAIN](distribution.mara.md#01M7BF6GWPMWDV4VT1BA7NEZYN) |

- Publish the CLI, Node library, and browser workspace through one versioned dispatcher with optional platform dependencies.
- Separate packages require callers to keep multiple versions aligned.
- Keep `LICENSE-SOUFFLE` and the manifest licence expression unchanged. Append [bundled notices](distribution.mara.md#packages) after the Rust inventory in `THIRD-PARTY-LICENSES`. Cargo misses Soufflé's sources and runtimes. Merging their texts into the crate list would attribute them to crates.

---

<a id="01M7CMW6YNXSQAS7H0ATKG4GH0"></a>

## Ship Linux native packages first and require Node 26.1.0 for direct execution

| Type | Decision |
| --- | --- |
| ID | ADR-KEEP-PLATFORMS-AND-NODE |
| Status | Accepted |
| Justifies | [REQ-RUN-WITHOUT-TOOLCHAIN](distribution.mara.md#01M7BF6GWPMWDV4VT1BA7NEZYN) |

- Ship native packages for 0.4.0 only on Linux x64 and arm64 with glibc. Defer macOS arm64 to a later release. Waiting for macOS would delay 0.4.0 until we can build Soufflé and test the packages on a Mac.
- Require Node 26.1.0 after rc.2 for `execve` error reporting. A spawn fallback keeps Node resident and needs signal forwarding.
- Windows needs different process and daemon support. Intel macOS and musl are outside the current platform set.

---

<a id="01M7CQ57SQY6M97NEDTA27K5WE"></a>

## Embed Mara in Node through a native addon

| Type | Decision |
| --- | --- |
| ID | ADR-NODE-NATIVE-ADDON |
| Status | Accepted |
| Justifies | [REQ-NODE-LIBRARY](hosts.mara.md#01M7BF6H09NQCQTEZA4WEZAXEZ) |

- **Decision** An N-API addon over the same Rust host code as the CLI, shipped in the native packages.
- **Rejected** The WASM engine with a host written in JavaScript. A second host would have to match the Rust one in file access, hashing, caching and running Soufflé.

---

<a id="01M82C8WTKAM5575JF0MN21ZA4"></a>

## Build the Linux binaries on Ubuntu 22.04

| Type | Decision |
| --- | --- |
| ID | ADR-LINUX-BUILD-IMAGE |
| Status | Accepted |
| Justifies | [REQ-RUN-WITHOUT-TOOLCHAIN](distribution.mara.md#01M7BF6GWPMWDV4VT1BA7NEZYN) |

- Build Linux packages on Ubuntu 22.04 for each architecture and check the glibc symbol floor.
- A newer build image can introduce symbols missing from glibc 2.35.
- Select and check GCC 11 on both release runners. GCC 11.2 through 11.5 ship identical `COPYING3` and `COPYING.RUNTIME` files for the [Linux notices](distribution.mara.md#packages). Static linker flags alone do not identify the compiler.
- For 0.4.0, keep the Rust symbol tables in `bin/mara` and `bin/mara.node`. We have no separate symbol archive. Preserving function names in native backtraces from bug reports outweighs the download and disk savings from stripping both binaries.

---

<a id="01M82C8WTKPTQCXJQT024J3GP5"></a>

## Publish from a dispatched workflow that defaults to a dry run

| Type | Decision |
| --- | --- |
| ID | ADR-DISPATCHED-RELEASE |
| Status | Accepted |

- **Decision** Dispatch the [release workflow](distribution.mara.md#release-workflow) manually and default to a dry run. Require CI to pass on the same version commit on `main`. The dry run covers package builds, packing, installation and the GLIBC floor that CI skips. Run `dev release publish` in one `Publish` job inside the `release` environment, which creates the plain `v<version>` tag on the recorded commit, publishes the verified npm packages via `dev-npm`, and creates the GitHub release with its commit-based notes, tarballs and `SHA256SUMS`.
- **Decision** Let the version choose the npm dist-tag (`next` for a prerelease, `latest` for a stable version, or `old` when that tag is already on a higher version) through `dev-npm publish`, and drop the workflow's `dist_tag` input. Run Registry check on both Linux platforms after Publish to verify `npx` and full installation from npm; a failure there still fails the workflow, though the tag, packages and GitHub release are already public.
- **Decision** A live run publishes the packages of a successful dry run on `main` with the same commit. Without one, or without all of its artifacts, it is a full run that packs, builds, verifies and passes its own Dry run job before Publish. A separate dry run is therefore optional. The run's branch, commit, event and job results establish where the packages come from, because the checksums lie beside the tarballs in the same artifacts. A failed lookup stops the run.
- **Decision** Prepare records the dry run and its artifact IDs, and a rerun of failed jobs keeps them. Prepare no longer rejects a version whose tag or npm package already exists, so a rerun of a stopped release can continue through `dev release publish`. The run publishes the recorded packages or fails, also when a rerun of the dry run replaces them.
- **Decision** Keep the remaining release helper scripts (`release-prepare.sh`, `release-find-dry-run.sh`, `release-tarballs.sh`, `release-npx-check.sh`) and test them against loopback servers and disposable Git remotes. Dry runs skip Publish and Registry check, and call `dev release publish --dry-run` on `main`.
- **Decision** In a job on each Linux platform that waits for the native builds and the dispatcher build, which run side by side, serve the staged dispatcher and native tarballs on loopback. Run `npx --yes --ignore-scripts @convesoft/mara@<version>` with a fresh npm cache and no toolchain. Require the CLI, stdio MCP server, and daemon to report the same rule violation with bundled Soufflé. A direct install can hide a missing optional dependency.
- **Decision** Install pinned versions of `@convesoft/dev`, `@convesoft/dev-npm` and `@convesoft/dev-cargo` (`0.5.0` or later) with their install scripts allowed and no cache in release jobs, and use `dev release apply` to bump the workspace version for a release pull request.
- **Rejected** Keeping custom shell scripts for npm publication, dist-tag checking, tagging, release notes and asset attachment alongside `dev`. They duplicated `dev release publish` and `dev-npm publish` across seven scripts and required two approvals in the `release` environment.
- **Rejected** Publishing on every merge that changes `CHANGELOG.md` would turn a changelog edit into a release.
- **Rejected** Publishing from the integration branch would conflict with the release environment’s branch policy and existing provenance.
- **Rejected** Automatic dry runs on every push to `main` could delay a manual release on the same ref.
- **Rejected** One run that waits for approval between the dry run and publication would leave approval as the only step before publication and hold up later runs of the ref.
- **Rejected** Release branches or a commit input, so that both runs keep their commit while `main` moves. An older commit checked out from `main` gives npm provenance the wrong commit. A branch needs a wider environment policy and its own protection.
- **Rejected** Dry runs on pull requests that change release inputs cannot verify the final commit on `main`.

---

<a id="01M82C8WTKTJW5PRD24K1XRBES"></a>

## Require correctness on both Linux architectures

| Type | Decision |
| --- | --- |
| ID | ADR-CI-CHECKS |
| Status | Accepted |

- Validate the project and zban on both Linux architectures for every pull request and push to `main`. Require affected functional tests, lint, formatting, WebAssembly and optimized checks on pull requests. Run the full set on `main` for every push that changes more than `.zban/`. The code of any other push has its full run on an earlier commit.
- Before submission, run `dev checks` locally: formatting, lint, types, the full functional suites and validation. The required pull request checks already cover WebAssembly and optimized behavior for the changes that need them. Repeating them locally added a release build and an exclusive performance run to every push. CPU growth tests run nightly and in `dev checks --variant performance`, which remains for changes to performance-sensitive code.
- Run the Hosts, Native and Release jobs concurrently on each architecture. Give each a job of its own name and require every result explicitly, so that a skipped or cancelled job cannot satisfy branch protection.
- For broad changes, keep on Hosts only the CLI integration binary that needs the builds of the hosts and Chromium. Run every other test of the debug build in the Native jobs, the unit tests of each crate among them. They compile all of these tests and need no browser setup. One filter defines Hosts and Native runs its complement, so that no test falls between them. A runner's four cores bound how fast it runs its tests, so more shards shorten the run and more tests on one runner do not.
- Give each test to a Native job by a hash of its name. Each test then runs in exactly one job, and a new test or binary needs no assignment. The hash ignores durations, so compare the jobs' elapsed times before changing their number.
- Share the tests of the Hosts binary between the Hosts jobs by their position in its list. A hash of its ten names left the four longest in one job.
- Give each check that is not split one job of a full run: project validation and zban the first Hosts job, the npm tests the last, and the doctests the first Native job. Run the npm tests beside the last job's own tests, two of which take most of its time and leave cores idle.
- Start 14 jobs for a full run: two Hosts, four Native and one Release job on each architecture. The organization's Team plan runs 60 jobs at once, so four such runs start without waiting. The jobs of further runs wait for a runner.
- In each job, run the setup action and the restores of the caches side by side and wait for all of them once. They need nothing from each other, and one after another they delay every job of a run.
- Let squash auto-merge land a pull request that [is behind `main`](distribution.mara.md#merge-without-the-latest-main). The full run on `main` detects pull requests that pass separately but fail together, and a release needs that run to pass for its code.
- **Rejected** Two functional shards per architecture, balanced by whole test binaries and their measured durations. One runner ran five binaries with 969 s of test time in 136 s, and no assignment of binaries to two runners could shorten the longer one below that.
- **Rejected** One matrix job for the Hosts or the Native shards. The required check would read one result for all of them, and GitHub [has reported success](https://github.com/orgs/community/discussions/211624) for a matrix in which no runner took one job.
- **Rejected** Ten jobs for a run, with one Hosts job and three Native jobs on each architecture. They fit two runs into the 20 concurrent jobs of the free plan, which no longer binds. Hosts took 179 s on x64, the median of five runs, and moving work between ten jobs could not bring a run below about 155 s.
- **Rejected** A job of its own for the unit tests and the npm tests, beside two Hosts and three Native jobs. It compiled again what the Native jobs compile anyway, for 7 s of unit tests, while three Native jobs still took up to 151 s.
- **Rejected** The npm tests in a Native job. Its own tests keep all four cores busy, so the npm tests would add their 38 s to it.
- **Rejected** Native shards by count or by slice in place of the hash. None of the three kinds knows a test's duration. With the durations of one run, the slowest of three shards would need 70 to 81 s for its tests under each kind, and where three tests of 25 to 43 s land decided the order.
- **Rejected** A container image with the toolchains. A job pulls it on every start, and an image of 0.5 to 0.6 GB took 20 to 30 s, about as long as the whole setup of a Native job.
- **Rejected** A cache entry for `node_modules`. Restoring its 75 MB took as long as `pnpm install`, which verifies the lockfile as well.
- **Rejected** Requiring the latest `main`, with a GitHub App that updates stale branches. Each merge made the other branches stale, so most pull requests repeated their checks, and the updater served one pull request at a time.
- **Rejected** A merge queue. It would require another check even when the branch already includes `main`.

---

<a id="01M7BGRHX3NVNZS0NGQ0BKPSH1"></a>

## Deliver agent guidance from the binary, not a skill

| Type | Decision |
| --- | --- |
| ID | ADR-GUIDE-IN-BINARY |
| Status | Accepted |
| Justifies | [REQ-AGENT-GUIDE](agents.mara.md#01M7BGRHWB2MGXEY5G41YP8E0G) |

- **Decision** The guide is compiled into the binary and delivered by `mara prime` and the MCP server instructions, as [zban](https://github.com/convesoft/zban) does.
- **Rejected** A standalone skill, as in 0.3.0. It was installed separately and had to be matched to the binary's version by hand.

---

<a id="01M7BH0XEYXZXY3ZD8NNYGS0GM"></a>

## Without a project, advertise only initialization

| Type | Decision |
| --- | --- |
| ID | ADR-INIT-NOTE-WITHOUT-PROJECT |
| Status | Accepted |
| Justifies | [REQ-AGENT-GUIDE](agents.mara.md#01M7BGRHWB2MGXEY5G41YP8E0G) |

- **Decision** Outside a project, `mara prime` and the MCP instructions say how to initialize one, and nothing more.
- **Rejected** The full guide everywhere. It fills the context of projects that do not rely on Mara.
- **Rejected** No output at all. Nothing would tell a user or agent how to start.

---

<a id="01M7CMW6YBVK2FYK2AQA7XAT6Y"></a>

## Keep the agent guide independent of the project's schema

| Type | Decision |
| --- | --- |
| ID | ADR-STATIC-AGENT-GUIDE |
| Status | Accepted |
| Justifies | [REQ-AGENT-GUIDE](agents.mara.md#01M7BGRHWB2MGXEY5G41YP8E0G) |

- **Decision** One guide per binary, which sends the agent to schema inspection.
- **Rejected** Listing the project's types and ID prefixes. MCP instructions are sent once per connection, so the list goes stale after a schema edit, and a large schema exceeds the size limit.

---

<a id="01M7BF6GRR25T2FSC1KYQYW41V"></a>

## Key derived values by content

| Type | Decision |
| --- | --- |
| ID | ADR-CONTENT-KEYED-VALUES |
| Status | Accepted |
| Justifies | [REQ-WORK-FOLLOWS-CHANGE](performance.mara.md#01M7BF6H3A6YQ43351V9YSV3SQ) |

- **Decision** Each derived value has its own key, built from the hashes of the inputs it reads.
- **Rejected** One fingerprint over the repository. Any unrelated file, `.git` change, failed request or idle period dropped everything.
- **Rejected** Keys from paths or timestamps.

---

<a id="01M7CMW6YZ0S1DPP7T8AD7A3DQ"></a>

## Filter inputs through the project's `.gitignore` files

| Type | Decision |
| --- | --- |
| ID | ADR-GITIGNORE-FILTERS-INPUTS |
| Status | Accepted |
| Justifies | [REQ-ONE-PROJECT-PER-OPERATION](project.mara.md#01M7BF6H8ND7YSXFMWCM0KXAAY) |

- **Decision** Include patterns select documents and code files, and `.gitignore` files in the project tree exclude them.
- **Rejected** Configuration patterns only. Every project would list `target/`, `node_modules/` and its build output itself.
- **Rejected** Git's global excludes and `.git/info/exclude`. They differ per machine, so hosts would disagree.

---

<a id="01M7BF6GTKYKE4FRPM8A80VXFJ"></a>

## Require work counts and report scaling nightly

| Type | Decision |
| --- | --- |
| ID | ADR-COUNTERS-GATE-PULL-REQUESTS |
| Status | Accepted |
| Justifies | [REQ-WORK-FOLLOWS-CHANGE](performance.mara.md#01M7BF6H3A6YQ43351V9YSV3SQ) |

- Require deterministic work counts and release-only correctness on every push to `main` that changes more than `.zban/` and on pull requests that change the CLI, engine, optimized tests or their inputs. Rebuilding the optimized CLI for unrelated test or documentation edits delays feedback without exercising changed code.
- Run CPU growth measurements and both 64× work-counter tests as [advisory nightly checks](distribution.mara.md#continuous-integration) on hosted runners. Shared runner load can change how many samples a measurement needs. Repeating the measurements on each push delays feedback and can block unrelated changes.
- [REQ-TIME-BUDGETS](performance.mara.md#01M7BF6H47MJ8H16R3B4S7750T) applies only to `omahawk`. Run Hyperfine manually before each release. A nightly runner on `omahawk` would require keeping the reference host available even when no release is planned.

---

<a id="01M7DTPFQMCA1VN75741RKEDR6"></a>

## Time the scaling test in CPU time, with one early look and 60 runs near the limit

| Type | Decision |
| --- | --- |
| ID | ADR-SCALING-CPU-TIME |
| Status | Accepted |
| Justifies | [REQ-NEAR-LINEAR-SCALING](performance.mara.md#01M7BF6H3K1M4HMG6CW2B85VQK) |

- Compare median CPU time. After five rounds, pass pairs more than four standard errors below the limit. For the other pairs, use 60 runs per size and decide once on all medians.
- Repeated evaluations until a pair passes bias the estimate. Wall time includes unrelated scheduling delays.

---

<a id="01M7F8TYKM1HAKA1YQ5NFNKBJC"></a>

## Alternate the hub's other row keys between the lengths of `Type` and `ID`

| Type | Decision |
| --- | --- |
| ID | ADR-HUB-ROW-KEYS |
| Status | Accepted |
| Justifies | [REQ-NEAR-LINEAR-SCALING](performance.mara.md#01M7BF6H3K1M4HMG6CW2B85VQK) |

- Alternate `Tags` and `No` on the item with many inbound links to expose repeated scans for both four-byte and two-byte keys.
- Uniform keys make length checks cheap enough to hide quadratic scans.

---

<a id="01M9TBM7XSQTGE942HB1CE2DQH"></a>

## Keep Soufflé's proof for each row despite repeated scans

| Type | Decision |
| --- | --- |
| ID | ADR-SOUFFLE-ROOT-PROOFS |
| Status | Accepted |
| Justifies | [REQ-EXPLAIN-OUTCOMES](rules/evaluation.mara.md#01M7BF6HCQX66B3MYRH5BZM6BE) |
| Justifies | [REQ-NEAR-LINEAR-SCALING](performance.mara.md#01M7BF6H3K1M4HMG6CW2B85VQK) |

- Keep one Soufflé `explain` command per selected row. Explaining only the requested page would hide failures on later pages and change the exit status. Reordering commands can change which proofs survive a timeout.
- In Soufflé 2.5, `ExplainProvenanceImpl.h` starts `findTuple` at the first tuple for each root proof. Explaining all *n* distinct rows visits *n(n + 1)/2* tuples in any order. An index on Mara's proof leaves cannot shorten that scan.
- The console has no indexed or bulk command for root proofs. `subproof` needs a label from a truncated tree. `query` returns matches and `measure` prints statistics. Neither returns proofs.
- At 16,000 sources, `gate_and_proof_growth_per_doubling` explains 160 rows with 64 folded tag leaves each. To measure root lookups separately, replace the rule and its tag helpers with `incoming(m,s) :- edge(_,s,m,_,_), item(s,_,_,_,_,_), title(s,t), folded(t,_).`
- With that rule, `query report links --id REQ-HUB --limit 1` targets 16,000 rows. The 128,008,000 tuple visits can exceed the default 10 seconds. The gate outcome and completed proofs stand. Unfinished rows report the time limit.

---

<a id="01M7F9N0JK7BSWE98V9VTCGBV0"></a>

## Exempt the converter from the scaling test

| Type | Decision |
| --- | --- |
| ID | ADR-NO-CONVERTER-SCALING |
| Status | Accepted |
| Justifies | [REQ-NEAR-LINEAR-SCALING](performance.mara.md#01M7BF6H3K1M4HMG6CW2B85VQK) |

- Check conversion work on a fixed legacy project. Exclude this one-time operation from the scaling corpus.
- Generating legacy corpora at several sizes adds tooling for a single migration.

---

<a id="01M8094G2DV9JZ35C8VRMFPWYV"></a>

## Run the repository's tasks with Nx and nx-rust

| Type | Decision |
| --- | --- |
| ID | ADR-NX-RUST-TASKS |
| Status | Retired |

- Use Nx and `@convesoft/nx-rust` to order and cache Cargo, JS and WASM tasks per worktree. Run crate tests with nextest and doctests with Cargo. Cache Cargo dependencies separately for debug and optimized builds. Omit workspace binaries that a fresh checkout rebuilds. Run selected optimized tests uncached.
- On pull requests, select projects with Nx and Rust tests with nx-rust. Collect coverage nightly per architecture to keep instrumentation off the push path. Run full suites on shared changes and on `main` because coverage can miss compile-time dependencies.
- Select tests by coverage, those that start the CLI among them: since cargo-affected follows the executables that tests start and nx-rust 1.0.0-rc.5 trusts that coverage, a one-line change to the CLI runs about 50 of its 777 tests. Select by path what coverage misses, with rules beside the workspace manifest: the host tests, whose code runs inside Node or a browser, and the tests that end `mara` by a signal, which then writes no coverage. Keep path selection for a change confined to a CLI suite, to the packages or to the Node addon, where it is exact and needs no baseline. Run full suites when no baseline matches.
- Run `mara:validate` with `--bin mara` so Cargo resolves the same workspace features as nextest. Selecting `--package mara` can replace the executable during a test and change which daemon serves it.

---

<a id="01MAVE7890ZSQFAGAFHH5EFQDG"></a>

## Run the repository's tasks directly through dev

| Type | Decision |
| --- | --- |
| ID | ADR-DEV-COMMANDS |
| Status | Accepted |
| Supersedes | [ADR-NX-RUST-TASKS](#01M8094G2DV9JZ35C8VRMFPWYV) |

- Declare the repository's tasks directly in four `dev.toml` files: the root (`format`, `lint-js`, `assumptions`, `check`, `checks`, `evidence`, `setup`, `doctor`, `[release]`), `crates/` (`build`, `addon`, `wasm`, `browser`, `lint`, `types`, `test`, `test --variant affected`, `check`, `checks`, `wasm-check`, `checks --variant performance`), `packages/mara-npm/` (`types`, `test`, `check`, `checks`, `pack-dispatcher`, `pack-native`, `verify-install`, `publish`), and `souffle/` (`native`, `wasm`).
- [`dev`](https://github.com/convesoft/dev) 0.5.1 orders tasks with `needs`, runs independent steps side by side through its own slot queue (`~/.config/dev/config.toml`), selects affected projects with `--changed` and `affected_by`, and invokes Cargo, nextest, cargo-affected, TypeScript, oxlint, oxfmt, Vitest and the packaging scripts directly without Nx or `@convesoft/nx-rust`.
- Local repeat runs without changes no longer reuse an Nx task cache; Cargo's incremental/dependency artifacts and Soufflé's per-user cache remain.
- Keep `crates/mara` validation on `cargo run --locked --quiet --bin mara -- --no-daemon project validate` so Cargo resolves the same workspace features as nextest.
- Keep only the worktree hook in `t3.json`, running `dev setup`.
- **Rejected** Keeping Nx and `@convesoft/nx-rust` solely for task ordering, caching and test selection now that `dev` 0.5.1 handles multi-project task graphs and `cargo-affected` selects Rust tests directly.

---

<a id="01MAPKFG6AVSPGZWDGFA906C2W"></a>

## Unify third-party features with cargo-hakari

| Type | Decision |
| --- | --- |
| ID | ADR-HAKARI-FEATURES |
| Status | Accepted |

- Every crate depends on the generated `crates/workspace-hack`, which selects the features that the whole workspace needs of each third-party crate. A command for one crate then uses the builds of a workspace command. Before, `napi` alone made `cargo nextest run -p mara` compile 43 third-party crates again.
- `crates:lint` and CI run `cargo hakari generate --diff` and `cargo hakari manage-deps --dry-run` so stale features fail checks. When they fail, run `cargo hakari generate` and `cargo hakari manage-deps`.
- The keys of the Cargo caches in CI include the manifest of `crates/workspace-hack`, because a change of features there can leave `Cargo.lock` as it is. CI downloads cargo-hakari as a prebuilt binary without a cache, as it does cargo-nextest.
- Keep `unify-target-host = "none"`. The default adds the features of build scripts to what ships. The build script of tree-sitter uses `serde_json` with `preserve_order`, which changed the order of keys in the tools that `mara mcp` lists.
- Leave `wasm32-unknown-unknown` out of the platforms. The browser module then keeps its own small set of features.
- Cargo's `unused_dependencies` lint stays on, except in `workspace-hack`, which uses none of its dependencies, and in `mara-wasm`, which is empty on the host. A crate that the lint reports for `workspace-hack` imports it with `use workspace_hack as _;`.
- **Rejected** Cargo's `resolver.feature-unification`. It needs a nightly toolchain.

---

<a id="01MAFFPBSYYDY7H4Q41Z1S8RHP"></a>

## Test JavaScript with Vitest in TypeScript

| Type | Decision |
| --- | --- |
| ID | ADR-VITEST-TYPESCRIPT |
| Status | Accepted |

- Run every JavaScript test of this repository with Vitest and write it in TypeScript. Projects that use Mara run Vitest, so Mara has to read its reports. With the same runner here, one reporter profile covers both and these tests exercise it.
- Check the types with `tsc --noEmit` in the `types` tasks of `crates/dev.toml` and `packages/mara-npm/dev.toml`, because Vitest removes types without checking them.
- Keep the published files and the packaging scripts in JavaScript, which Node runs without a build.
- Run the tests of the installed packages in `dev verify-install`, not in `dev test`, because they need the packed tarballs. A script starts Vitest for them, because Vitest's command line refuses `--registry`.
- The Rust tests of `mara::hosts` prepare the fixtures and run one Vitest file each. They keep the markers, so nextest reports the host tests. A file in which no test ran fails.
- **Rejected** `node:test` with TypeScript. It needs no dependency, but Mara would need a second JavaScript reporter profile.

---

<a id="01MAQ6TEC3K0DJX05RZMZB11DF"></a>

## Share test code between suites through support modules

| Type | Decision |
| --- | --- |
| ID | ADR-TEST-SUPPORT-MODULES |
| Status | Accepted |
| Enforcement | Behavioral |

- Keep the code that two or more suites of `mara` share in `crates/mara/tests/support/`. Each file there holds what one group of suites uses. Each suite includes the file by its path, as a string literal that ends in the file's path from `crates/mara/tests/`, such as `support/grammars.rs`.
- CI derives the suites to run for a changed support file from those includes. It runs the affected tests and the optimized tests for a support file that no suite includes, that another support file may include, or that the change deletes or renames.
- **Rejected** A crate for test support. Each edit would rebuild every suite, and CI could not tell which suites use the change.
- **Rejected** One support module for all suites. Each edit would select every suite, and each suite would warn about the items it does not use.
- **Rejected** A table of the suites kept by hand. Every new support file would edit a sensitive CI script.

---

<a id="01MAPY762W6E9ZKN809V9YW3RK"></a>

## Fail the lint on a clone of a value that is never used again

| Type | Decision |
| --- | --- |
| ID | ADR-REDUNDANT-CLONE-LINT |
| Status | Accepted |

- Turn on `clippy::redundant_clone` for every crate with code. Clippy leaves it off by default because it can miss a clone or report a needed one. On this repository's code, removing every reported clone compiled and passed the tests.
- Set the lint to `warn` in the root `Cargo.toml`. The `lint` target fails on every warning, so a plain `cargo clippy` reports the clone without failing.
- Every crate inherits the workspace's lints, except two. `mara-wasm` repeats the lint because Cargo refuses a lint level of its own beside the inherited ones. `workspace-hack` has no code and stays without it. The `lint` target also fails on a new crate without a `[lints]` table.
- `mara-wasm` is empty on the host. Only `mara-wasm:lint:wasm32` lints its code.
- **Rejected** the other Clippy lints for needless clones and conversions that are off by default. Most of their reports asked for a change of style or for worse code.

---

<a id="01MAYZHPAVMW28X8M1BC7JZGFW"></a>

## Quote a failed ignore pattern in file order in Blood

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-IGNORE |
| Status | Accepted |
| Justifies | [REQ-REFUSED-EDIT-CHANGES-NOTHING](authoring/writes.mara.md#01M7BF6HHTMM6D6QAF0BHFBCE6) |

- **Decision** Only when several groups of [ignore patterns](#01M7CMW6YZ0S1DPP7T8AD7A3DQ) with different fixed extensions fail to compile, let Blood quote the first failing extension group in file order. Retain the parser's message for that group. For example, with eight invalid groups ending in `.e0` through `.e7`, the Rust library quotes the pattern ending in `.e7` on x64. Blood quotes the one ending in `.e0`. Both report `error parsing pattern 0`.
- **Decision** This is a [library wording difference](distribution.mara.md#01MAYP88FBNBSZQ5QSV6HVH908). Keep `unsupported-gitignore`, its path and line, exit status, refusal and every input decision. Check both file orders, one invalid group and mixed valid and invalid groups. A refused edit must leave every byte untouched.
- **Rejected** Reproducing the Rust hash map's iteration order. Even the pinned Rust library can quote different groups on x64 and arm64 for the same file.
