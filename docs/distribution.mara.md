# Distribution

## Packages

Stable 0.4.0 ships native packages only for Linux x64 and arm64 with glibc 2.35 or later. Rule evaluation requires Landlock. [macOS arm64 support](decisions.mara.md#01M7CMW6YNXSQAS7H0ATKG4GH0) is deferred to a later release.

[Install the main package](../README.md#install-mara-040) with optional dependencies enabled. Releases after `0.4.0-rc.2` require Node 26.1.0 or later. See [CLI startup](#cli-startup) for platform and package errors.

The alpha tags through `0.4.0-alpha.5` are Git only. The npm tag `next` selects prereleases. `0.4.0-rc.1` ships the CLI, MCP server, daemon, and rules on Linux. `0.4.0-rc.2` adds Node, the browser, and the installed docs. `latest` stays on 0.3.0 until the stable release.

| Package | Platform | From |
| --- | --- | --- |
| `@convesoft/mara`, the dispatcher, with the Node library and the browser workspace from 0.4.0-rc.2 | Any | 0.4.0-rc.1 |
| `@convesoft/mara-linux-x64-gnu` | Linux x64, glibc | 0.4.0-rc.1 |
| `@convesoft/mara-linux-arm64-gnu` | Linux arm64, glibc | 0.4.0-rc.1 |

- The dispatcher depends on optional native packages at its own version. No install script compiles or downloads binaries.
- The native package holds `bin/mara`, `bin/souffle`, and, from rc.2, `bin/mara.node`. Both packages carry licences.
- Import the [Node library](hosts.mara.md#node-library-and-typed-clients) or [browser workspace](hosts.mara.md#browser-workspace) from the dispatcher. Read the installed version's `docs/index.mara.md` under `node_modules/@convesoft/mara/`. The package omits the repository's `.mara/`.

### Bundled notices

`THIRD-PARTY-LICENSES` lists the external normal and build dependencies that Cargo resolves for each target with the workspace lockfile. Workspace features can add crates that a package build omits. The browser module's list leaves out the build dependencies that `workspace-hack` declares for the Linux hosts, because its build script is empty and nothing of them ships. The generator credits each crate once per distinct text, including reviewed notices from nested directories.

Stable 0.4.0 adds two sections after the Rust inventory for shared sources and target runtimes. The inventory can include code the linker removes.

| Package | Notices |
| --- | --- |
| All three | Soufflé's additional UPL credits, JSON11, tinyformat, span, Chartist, its tooltip plugin, and Tablesort |
| Dispatcher | Emscripten JavaScript and WebAssembly runtimes, including musl, dlmalloc, and LLVM libraries and headers |
| Both Linux packages | Static libstdc++ and libgcc, with GPLv3 and the GCC Runtime Library Exception 3.1 |

Before packing offline, run `cargo metadata --format-version 1 --locked --filter-platform <triple> > /dev/null`. A target-only fetch can omit workspace dependencies that Cargo needs to resolve the inventory. Use `wasm32-unknown-unknown` for the dispatcher and the output of `rustc --print host-tuple` for Linux. GCC 11.4.0 identifies the reference texts. Release runners can use another GCC 11 minor. Review the runtime notices separately for other local toolchains.

When you change the Soufflé archive, Emscripten SDK, compiler, or build flags, compare the pinned sources with `packages/mara-npm/licenses/`. Check the profiler headers, Emscripten's `tools/system_libs.py`, file-specific credits, and both GCC texts. Copy the original notices verbatim. Update the source paths and revisions in `third-party-licenses.mjs` and the reviewed pins and hashes in `pack.test.ts`. Inspect the tarballs for each target.

### CLI startup

- The dispatcher selects the native package for `process.platform` and `process.arch`, and runs its `bin/mara`, with no shell, the caller's arguments, environment and standard streams, only when that package is installed for the dispatcher and its version equals the dispatcher's. Installed for the dispatcher means found in a `node_modules` folder on the dispatcher's own ancestor path, as npm, pnpm and `npx` install it, the first in the order of Node's resolution; a package that Node would find only in its global folders or through `NODE_PATH` counts as not installed.
- After 0.4.0-rc.2, `process.execve` replaces the dispatcher with the native executable at the same PID. Its path is `argv[0]`. Signals reach the native process directly and the caller observes its exit status or terminating signal.
- It starts no `mara` and exits 1 with a message on stderr in each of these cases:

| Case | The message names |
| --- | --- |
| Node older than the manifest minimum | The required and the found Node version |
| The operating system refuses execution | The executable path and the system error |
| A platform or architecture without a native package | The platform and architecture, and the supported platforms |
| Linux on which Node reports no glibc version (`process.report.getReport().header.glibcVersionRuntime`), such as musl | That glibc 2.35 or later is required, and the supported platforms |
| Linux with a glibc older than 2.35 | The required and the found version |
| The native package is not installed, or not at the dispatcher's version | The package and the version, and to reinstall `@convesoft/mara` with optional dependencies |

- If the system lacks a required `GLIBC_` version, the dynamic loader names it when starting the native `mara` directly.

## Build Soufflé

Build the pinned Soufflé 2.5 release under UPL-1.0. Use the repository root for both commands.

| Command | Output |
| --- | --- |
| `dev native` (`souffle/cached.sh native`) | `target/souffle-2.5/souffle` and its licence |
| `dev wasm --project souffle` (`souffle/cached.sh wasm`) | `target/souffle-2.5-wasm/` with `souffle.js`, `souffle.wasm`, and the licence |

Each command reuses a build of the same script and patches from `target/`, or else from [the per-user cache](#01MAFE8HYAVCNEF4JFV9TBR36Z). Without a match it builds Soufflé from source. Reuse needs neither Flex nor the Emscripten SDK. To clear the cache, delete `${XDG_CACHE_HOME:-~/.cache}/mara-build/souffle/`.

Both source builds need Flex 2.6.4. If `flex --version` reports another version or Flex is missing, build a private copy with a C compiler, Make and M4. Set `TMPDIR` to a writable directory on disk. The last two commands select and check Flex in the current shell.

```sh
tools=$(mktemp -d "$TMPDIR/agent.XXXXXXXX")
(
	set -e
	cd "$tools"
	curl -fsSLO https://github.com/westes/flex/releases/download/v2.6.4/flex-2.6.4.tar.gz
	echo 'e87aae032bf07c26f85ac0ed3250998c37621d95f8bd748b31f15b33c45ee995  flex-2.6.4.tar.gz' | sha256sum -c -
	tar -xzf flex-2.6.4.tar.gz
	cd flex-2.6.4
	./configure --prefix="$tools/flex"
	make
	make install
)
export PATH="$tools/flex/bin:$PATH"
flex --version
```

For a WebAssembly build, install the Emscripten SDK pinned in `souffle/build-wasm.sh` outside the checkout. Put `upstream/emscripten` on `PATH` for the build. `dev doctor` fails when `emcc` is not on `PATH`, even if a cached build lets `dev setup` succeed without the SDK.

Both scripts smoke test existing outputs before reuse. The WebAssembly script rebuilds if `souffle-emscripten.patch.sha256` beside the module is missing or differs from the SHA-256 of `souffle/emscripten.patch`. To reuse a build, the WebAssembly script needs Node and `sha256sum`. The native script still checks for CMake, Bison, a C++ compiler and its other tools except Flex.

Native execution looks for `souffle` beside the executable or addon. The browser package ships the module and loader. The checksum stays in the build directory.

---

<a id="01M9X8KK02SHJE8MXZNZWX16JG"></a>

### Build both hosts with the same proof formatter

| Type | Decision |
| --- | --- |
| ID | ADR-SHARED-SOUFFLE-PATCH |
| Status | Accepted |
| Justifies | [REQ-SAME-RESULT-ON-EVERY-HOST](engine.mara.md#01M7BF6GXHZNABX9R7NKPNGJNM) |

Both builds need `patch` to apply `souffle/records.patch` to Soufflé 2.5. The WebAssembly build then applies `souffle/emscripten.patch`.

The shared patch numbers records in proofs. It also lets the console read the `+` and `?` in the relation names that Soufflé makes, such as `+disconnected0`. Soufflé 2.5 crashes on a `subproof` command with such a name.

Each script checks `build.sha256` in its output directory before reuse. A missing checksum or a change to the script or the shared patch triggers a rebuild. A smoke test alone can accept a binary that prints [different proof labels](rules/evaluation.mara.md#01M7BF6HCQX66B3MYRH5BZM6BE).

---

<a id="01MAFE8HYAVCNEF4JFV9TBR36Z"></a>

### Keep Soufflé builds in a per-user cache

| Type | Decision |
| --- | --- |
| ID | ADR-SOUFFLE-USER-CACHE |
| Status | Accepted |
| Justifies | [REQ-SAME-RESULT-ON-EVERY-HOST](engine.mara.md#01M7BF6GXHZNABX9R7NKPNGJNM) |

- `souffle/cached.sh` copies a matching entry into `target/` when that has no current build. It then runs the build script, which checks the copy as it checks any existing build. It saves a build that passed.
- The key holds the SHA-256 of the build script and of every patch that the build applies. The native key adds the machine architecture. A changed script or patch therefore never finds an older build.
- Each entry lists the SHA-256 of its files. Refuse a copy that differs from the list, because a smoke test can miss damage. Publish an entry with a rename, because several worktrees can build at once.
- Save only a build with its licence, which the native package needs.
- The release workflow restores no cache, so it still builds with its pinned compiler.
- **Rejected** Caching inside the build scripts. Their text is part of the checksum, so the edit would invalidate every existing build and CI's cache keys. A build script that you run directly bypasses the cache.
- **Rejected** Symbolic links to the cache. A rebuild through a link would change Soufflé for every worktree.
- **Rejected** A per-worktree task cache. It belongs to one worktree.

---

## Continuous integration

Each pull request and push to `main` runs [seven jobs](../.github/workflows/checks.yml) in parallel on each of `ubuntu-22.04` and `ubuntu-22.04-arm`: two Hosts jobs, four Native jobs and Release. Each architecture's required check names every one of them and passes only when all succeed. A [test](../packages/mara-npm/tests/ci-jobs.test.ts) fails when a job is missing from the check or a part of the Hosts or Native tests has no job. A newer run cancels a previous run of the same pull request. CI publishes nothing.

| Job | Checks |
| --- | --- |
| Hosts, first | Always validate the project and check zban. On a full run, also run the first part of the tests in the `ci-functional` filter. On any other run, run the selected Rust and npm tests and integration suites. |
| Hosts, second | On a full run, run the second part of the tests in the `ci-functional` filter and the npm tests. On any other run, work out the scope and end. |
| Native, four jobs | On a full run, run the complement of the `ci-functional` filter, the unit tests of every crate included. Each job runs the tests whose names hash to it, and the first also runs the doctests of the workspace. None exists today. On any other run, work out the scope and end, within 6 s for half of the jobs. |
| Release | Check formatting, lint, hakari and types. Check WebAssembly builds and run optimized tests when their inputs change. |

Pushes to `main` run every check in the table for the entire workspace, except that a push that changes only `.zban/` needs only project validation and zban: no test, build or package reads the issues. On PRs, [suite selection](../.github/scripts/integration-scope.sh) compares the proposed merge with its base, counting both sides of renames. Changes under `docs/` and `.zban/` need only project validation and zban. So does a change to `AGENTS.md`, which no test, build or package reads. For the other files, use this table.

| Changed files | Functional tests |
| --- | --- |
| One or more CLI suites under `crates/mara/tests/` | Run those binaries on Hosts. For a changed file of `crates/mara/tests/support/`, run every suite that includes it ([ADR-TEST-SUPPORT-MODULES](decisions.mara.md#01MAQ6TEC3K0DJX05RZMZB11DF)). Only the `hosts` binary needs Chromium. |
| `crates/mara-in-process/tests/` | Select individual tests with nightly coverage. Keep the write pause test in a separate process because it changes the environment. |
| `crates/mara-node/` | Unit tests under `ci-units` and the `library_` host tests, including browser parity |
| npm or browser packages | npm Vitest suite, unit tests under `ci-units` and all host tests |
| Other crate changes, shared fixtures, a support file that no suite includes or that the change deletes or renames, or mixed categories | On Hosts, the Rust tests that nightly coverage selects with `cargo-affected`, affected npm tests via `dev test --project packages/mara-npm --changed`, and the debug performance binary whole |
| Any crate manifest or other path outside these categories | Full suites on the Hosts and Native jobs |

For private test edits, check formatting and lint only in the owning crate. Changes to `mara` or `mara-engine` production code require both WebAssembly checks and the `ci` profile of the optimized performance binary. Changes to `mara-wasm` require the WebAssembly checks. Changes to performance tests, their helpers or shared fixtures require the optimized tests. Combine these checks for mixed changes. Run all checks for manifest changes and unrecognized paths.

For affected changes, `ci-affected` selects individual Rust tests using [nightly coverage](../.github/workflows/coverage.yml). At 02:23 UTC, or when started by hand, each architecture takes cargo-affected at commit `c21ef98`, which no release holds yet, from a cache or builds it, and collects a fresh baseline with `llvm-tools` through `scripts/collect-coverage.sh`. The baseline holds every test of `ci-affected`, which leaves out only the performance binary: the collection sets up Chromium, the grammars and Soufflé's WebAssembly module as Hosts does, builds registry dependencies without instrumentation through a rustc wrapper, and records the coverage of the `mara` that the CLI tests start. PRs restore the tool and coverage database together. An older baseline includes intervening changes. Missing or incompatible coverage runs the full suites for that profile.

After each merge to `main` that changes more than `.zban/` the same workflow refreshes the baseline, so that a PR compares against a recent `main`. The refresh starts from the newest baseline, the tool and the builds of the dependencies, each from a cache, and lets `scripts/collect-coverage.sh` choose between `cargo affected collect --diff` and a full collection. A newer merge cancels the refresh of an older one, and a refresh, like the rerun of any run on `main`, publishes only while `main` holds the same code, `.zban/` aside, so merges in quick succession leave the baseline further behind until one refresh completes. A refresh in which no test yields new coverage publishes nothing either, and it fails unless every test it ran passed. A PR whose base has no baseline takes the newest one, and the changes since only widen its selection.

Coverage misses non-Rust inputs and two kinds of runtime work, and [rules](../Cargo.toml) in `[[workspace.metadata.affected.rule]]` select tests for each by path. Code that runs inside Node or a browser reports none, so a change to what those hosts are built from selects the host tests. A `mara` that a signal ends writes none, so a change to the code of `mara` selects the tests that end one so. Name a new test of that kind so that the rule's filter matches it. List a new test of either kind in [the selection check](../scripts/check-coverage-selection.sh). Coverage also misses files that builds or tests read or embed (`include_str!`), such as `crates/mara/tests/support/facts.dl`, templates, fixtures, queries, embedded guides/catalogs, Soufflé scripts/patches, `.config/nextest.toml` and `rust-toolchain.toml`, so path rules select the relevant suite or every test (`all()`) when they change.

Before a collection of every test publishes a baseline, that check edits one engine function in a private clone and runs the affected tests. The executed cases must equal the cases that cargo-affected selects and include each listed test. The check also verifies that changing a non-Rust rule input selects every test, and that removing the baseline runs the full suite of `mara-in-process`. A failure leaves the previous baseline in use. The check cannot find an unlisted test. It refuses a baseline that was not collected at `HEAD`, because the commits since also select tests and can hide a wrong rule. So a refresh that collects every test, by `scripts/collect-coverage.sh`'s choice or after a lost baseline, runs the check too, and one that re-collects only the affected tests publishes without it.

Put tests that call the library directly in modules under `crates/mara-in-process/tests/library/`. An edit to a test binary's root selects the whole binary.

The Hosts jobs and the nightly coverage share the [host prerequisites](../.github/actions/host-prerequisites/action.yml). They restore the pinned grammars from a cache entry keyed by the pins in `.mara/config.toml` and the built-in catalog, so a normal run downloads none. After a change to either file, a [script](../.github/scripts/add-grammars.sh) downloads them, tries a failed download again after 5, 20 and 60 s, and then fails the job with Mara's error. A run that restored the grammars skips the script, which would build `mara` only to confirm them: Mara checks a grammar against its pin each time it loads one, so a damaged copy fails `mara project validate` in the Hosts jobs.

A full run keeps on Hosts only the CLI integration binary that needs the builds of the hosts and Chromium. Every other test runs in the Native jobs, which have only native Soufflé and the Rust workspace, so a new test binary joins them. If it needs more, add it to the `ci-functional` filter in [nextest.toml](../.config/nextest.toml) and to the nextest command of the Hosts jobs, which builds only the binaries it names. Each Hosts job builds the hosts and native Soufflé before its tests, which install both, so a run passes when the cache holds no Soufflé.

To shorten a full run, add a shard of the kind whose jobs are the slowest, on both architectures:

1. Add a Hosts or Native job to each architecture in [ci.yml](../.github/workflows/ci.yml), with the next `shard`, and raise `shards` in every job of that kind.
2. Name it in the `needs` of that architecture's required check and add one `success` to the results that the check expects.
3. Raise the count of that kind and the number of jobs in the [test](../packages/mara-npm/tests/ci-jobs.test.ts), which names whatever is missing.

The last Hosts job runs the npm tests and the first the project validation, whatever their number. Each shard is a job of its own name and not one of a matrix, because [a matrix can report success](https://github.com/orgs/community/discussions/211624) for a job that no runner took. A run starts 14 jobs, so four runs fit the 60 concurrent jobs of the organization's Team plan. The jobs of a fifth wait.

`library_timing` allows the event loop of its Node process a wait of at most 200 ms. nextest gives it every test slot, but does not hold back the npm tests beside it. It runs last in the first Hosts job, away from them. If a new host test moves it to the last job and it fails there, run the npm tests before the host tests.

At 02:23 UTC each night, [Nightly performance](../.github/workflows/performance.yml) checks CPU growth and 64× work counts on both architectures on `main`. To start the same advisory checks manually, run `gh workflow run performance.yml --ref main`. The jobs skip other refs. Each job summary shows failing operations and measured growth for scaling regressions. It links to changes since the last scheduled run that passed on both architectures.

On a full run, each Hosts job starts the optimized WebAssembly build of the browser package before it installs the host prerequisites. Release starts the optimized build of the performance tests before lint, whenever it runs those tests. Each build runs in the background, in a build directory that the steps beside it do not use. The later command runs the same build under the same condition, so it waits for the build, finds it done and reports any error itself. A [test](../packages/mara-npm/tests/ci-early-builds.test.ts) keeps each pair alike. Start no build that a later command does not wait for: it could still run while a step saves Cargo's build directories.

Debug builds optimize registry dependencies at level 1, as the [workspace manifest](../Cargo.toml) sets, because the tests compile grammars with them. The keys of the Cargo caches do not cover the profile, so raise their version when it changes. The Native jobs restore the debug builds that the first Hosts job saves. Both build the same registry dependencies.

Each job that sets up the toolchains first restores the pinned Rust toolchain from a cache entry keyed by the runner image, the architecture and `rust-toolchain.toml`. `rustup toolchain install` then finds it installed and downloads nothing. A restore that did not complete counts as a miss, so the job removes what it left and installs the toolchain anew. When the entry is missing, the Release job of that architecture saves it after setup, on any run that does more than validate. A run that only validates restores the entry and never saves it. The steps are in [checks.yml](../.github/workflows/checks.yml) and not in the shared setup action, because the release workflow uses that action and restores no cache.

The setup action and the restores of the Rust toolchain, Cargo's build directories, Soufflé and the coverage baseline need nothing from each other, so each job starts them as [background steps](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepsbackground), and one `wait-all` step waits for all of them. Only then can a step read their outputs or use the tools. The toolchain is still being restored while the setup action runs, so CI passes `rust: "false"` to it and installs the toolchain after the wait. The release passes no input, so the action installs it there. A [test](../packages/mara-npm/tests/ci-jobs.test.ts) fails when a restore or the setup action does not run in the background, when a background step stands below the wait and when a step above it reads an output of one. A new restore needs no change of the test. actionlint 1.7.12 does not know `background` and `wait-all` and reports each of them as a syntax error.

The setup action takes pnpm from its npm package for the runner's architecture and checks it against a pinned SHA-256. After a change of `packageManager` in `package.json`, put that version and the SHA-256 of both `@pnpm/exe.linux-x64` and `@pnpm/exe.linux-arm64` of it in the [action](../.github/actions/setup/action.yml). While the two versions differ, a test fails, and every job fails in the setup with a message that names the file and the values.

Use full Git history with the `v0.3.0` tag, the pinned Rust toolchain, Node 26.1.0 or later, the repository's pnpm, cargo-nextest 0.9.152 and cargo-hakari 0.9.39. Install cargo-hakari with `cargo install cargo-hakari --version 0.9.39 --locked`. Install dependencies with `pnpm install --frozen-lockfile` and the pinned Chromium with `pnpm exec playwright install chromium`. Build both Soufflé targets (`souffle/cached.sh native` and `souffle/cached.sh wasm`) and cache the pinned grammars with `mara code add rust` and `mara code add typescript` before validation.

---

<a id="01MAPHD14JPNFQ9R6H0CZJSTJN"></a>

### Copy compiled dependencies between worktrees

| Type | Decision |
| --- | --- |
| ID | ADR-COPY-DEPENDENCY-BUILDS |
| Status | Accepted |

- The setup of a new worktree runs `scripts/copy-dependency-builds.sh`, which copies the debug builds of the third-party crates from the main checkout. The first build then compiles only the workspace crates.
- `scripts/refresh-coverage-baseline.sh` builds the tests in the main checkout whenever it refreshes the baseline, and also when that has no debug build. A missing build never causes a collection, which can lose a current baseline. One build of the whole workspace is enough, because a command for one crate uses the same builds ([ADR-HAKARI-FEATURES](decisions.mara.md#01MAPKFG6AVSPGZWDGFA906C2W)).
- Copy without comparing lockfiles. Cargo checks every copied build and compiles again what does not fit.
- Hold Cargo's build lock on the main checkout while copying. Skip the copy when Cargo is building there, because it could hold half of a crate, or when the lock is missing or unreadable.
- When the copy fails, say so and let Cargo build the dependencies. The setup must not depend on it.
- Omit the workspace crates. Their sources are newer in the new worktree, so Cargo would build them again.
- **Rejected** Copying from any worktree. A crate can keep an absolute path to the place that compiled it, and a worktree is deleted after its merge. The choice between worktrees also needs rules that one source does not.
- **Rejected** One target directory for all worktrees. Its lock makes concurrent agents wait for each other, and their builds of `mara` replace each other.
- **Rejected** A per-user cache as for Soufflé. It needs a step that saves and one that prunes several gigabytes, and the main checkout already holds the same files.

---

### Select tests locally

`dev test --changed --variant affected` selects affected projects via `dev`'s `--changed` and `affected_by` rules, and inside `crates/` runs `cargo affected run -- --workspace --locked` against the baseline in `target/affected/coverage.db`. Without a baseline, `cargo-affected` runs every test. It needs cargo-affected at the commit that the nightly pins, and never stands for the full suites before submission.

- The change is everything since the merge base with the remote default branch (`origin/main`), with uncommitted and untracked files. Passing `--base <revision>` (`dev test --changed --base <revision> --variant affected`) selects against another base when `dev` decides which projects changed; inside `crates/`, `cargo affected run` ignores `--base` and `DEV_BASE` and always compares the working tree against the coverage collection commits recorded in `target/affected/coverage.db`.
- After cloning, run `scripts/refresh-coverage-baseline.sh` once. It collects the baseline in the main checkout under the default profile through `scripts/collect-coverage.sh`, linking Soufflé and the Node addon beside the instrumented `mara` in `target/affected/build`. A worktree never collects.
- A new worktree runs `scripts/copy-coverage-baseline.sh` in its setup, after installing the dependencies and copying Soufflé. `[setup]` in [dev.toml](../dev.toml) lists the steps, which `dev setup` runs. [t3.json](../t3.json) calls it in the script `Set up a worktree`. T3 Code runs that script only after it is imported once in the project's settings on each machine. It offers no import for a script whose name or command a saved one already has, so after a change here, edit the saved script or delete it and import again. The script copies `target/affected/coverage.db` from the main checkout, or nothing when that has none. A baseline of an older commit stays valid: the changes since count as changes of the worktree, so selection only widens.
- After a pull request merges, the agent that followed it runs `scripts/refresh-coverage-baseline.sh` again. An agent that begins an issue runs it too, because each machine has its own main checkout and the merge may have come from another one. It refreshes when the last refresh is 10 or more commits behind `main`, not counting those that change only `.zban/`, or when a commit since changed `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`, and only if the main checkout is on a clean `main`, which it fast-forwards. Refreshes of one checkout run one after the other, and each records the commit at which it started, because `main` can move during a collection.
- A refresh re-collects the tests that the commits since the last one affect via `cargo affected collect --diff`, with 8 test threads and through Berth where installed, so that other work on the machine goes on. After commits that change no Rust code only the tests whose `mara` is stopped on purpose run, they yield no coverage, and cargo-affected ends with an error while keeping the existing database intact. The script accepts that failure if `baseline_kept` confirms every test that ran passed. After another failure it collects every test if the database is gone, and otherwise fails without counting the refresh as done. `--force` collects every test in any case.
- Read `target/affected/coverage.db` only through cargo-affected.

### Combine the local test reports

`dev evidence` runs the suites of `dev test`, gives their reports to Mara for one candidate and prints what they prove. It writes the rows of [`test-results`, `test-execution` and `unmatched-cases`](results.mara.md#read-the-states) to `target/evidence/`. For partial evidence, name the suites to run, as in `dev evidence mara-npm` or `dev evidence mara-engine`.

`dev test` writes these reports:

| Suite | Report |
| --- | --- |
| Rust workspace | `target/nextest/default/junit.xml` |
| `mara-npm` | `target/vitest/mara-npm.json` |

- The candidate is the commit. With uncommitted changes, it is the commit and the Git tree of the files, as `<commit>+tree.<tree>`.
- Another test run in the same checkout can replace the report of a crate. The command then stops without evidence. Run it again.
- The run fails when a suite fails, a linked test has the state `fail`, `error`, `flaky`, `ambiguous`, `stale` or `not_a_test`, or a case fits no test. It lists linked tests that are `not_run` or `skipped` and counts those that are `unavailable`, without failing.
- `dev verify cli` and `dev verify writes` run under no test runner, so the markers in their files are `not_a_test`. The run lists them with their command and does not fail. It neither runs them nor counts them as proof. The script names both files, and a marker without a test in any other file still fails the run.
- The tests of the [installed packages](#release-workflow) need packed tarballs, so they are `not_run` here. Their own report, `dist/verify-install.json`, stays apart.
- `mara-engine::diagnostic_memory` has its own test harness, so no test in source fits its case. The script names it as the one accepted unmatched case and fails if its suite ran without reporting it.

---

<a id="01MAMZV3PZGFRD2EB4M48QRVXR"></a>

### Take test evidence only from its own run

| Type | Decision |
| --- | --- |
| ID | ADR-TEST-EVIDENCE |
| Status | Accepted |
| Enforcement | Behavioral |

- Remove the reports, run the suites and read what they wrote in one command. A suite without a report then fails the command, and no earlier report can stand for it.
- Mark the results complete only when every suite ran and passed. After a failure a report can lack cases, because Vitest leaves out an error that no test caught.
- Name the candidate before the run and again after the queries. Discard the evidence when they differ.
- Take only reports of this run. Give Vitest a file in a new directory, which no other run writes or removes. The path of nextest's report (`target/nextest/default/junit.xml`) is fixed, so require that the output of the run names the run ID in the report.
- **Rejected** Combining the reports of an earlier `dev test`. No report names the source that it tested, so an old one would count for the new candidate.
- **Rejected** Comparing the times of reports and files. A checkout changes the times of files, and a report that another run wrote is as recent.

---

### Check a port

Another implementation of `mara`, such as a port to Blood, has to pass the checks of the Rust one. Both take any executable. Put the pinned `souffle` beside it, as the [native package](#packages) does.

```sh
MARA_BIN=/path/to/mara cargo nextest run --locked --package mara \
  -E 'kind(test) & not binary(hosts)'
dev verify cli /path/to/mara
```

- `MARA_BIN` names the executable that the tests in `crates/mara/tests/` start, by its absolute path. Without it they start the `mara` of the build. The filter leaves out the suite `hosts`, which tests the Node addon and the browser module.
- On 2026-12-28, 651 of the 660 tests outside `hosts` and `performance` failed with an executable that does nothing. The published 0.4.1-rc.5 failed 65 of them, because a release build has no [test hooks](authoring/writes.mara.md#01M7FCGJEWJ4EG946TYEVJAMW1). The test build of a port needs the hooks that `crates/mara/src/hooks.rs` lists.
- The unit tests in `crates/*/src` and the suites of `mara-engine` and `mara-in-process` test only Rust code. A port needs tests of its own for what they cover. [ADR-SOUFFLE-SANDBOX](rules/decisions.mara.md#01M7K4XZPESXME0JGJMP2CAXPS) and [ADR-SANDBOX-REQUIRED](rules/decisions.mara.md#01M7K4XZRS4DDAREPZSWC0WZF7) have no other proof.
- `dev verify cli` runs the cases of `reference/cases.mjs` with the executable and with the published release that `reference/cli.mjs` pins, on the same disposable projects. It compares output, exit status, files and modes. Without an executable it compares `target/debug/mara`. After `--`, `--only <prefix>` selects cases by ID, and `--whole` prints long texts instead of their hashes. The first run downloads the release and checks its integrity.
- It replaces only the directory, the version in the answers of `mara --version` and the MCP server, the scan hash of a verification snapshot, which covers that version, the cursor after its page, each new MID and, where a new MID exists, hashes. It runs in direct mode, so the daemon, timing and the debug hooks are left to the suites.
- Test a Node addon and a browser module with the suite `hosts`, each named by its absolute path. A variable that you leave out stands for this build.

  ```sh
  MARA_BIN=/path/to/mara MARA_NODE_ADDON=/path/to/mara.node MARA_BROWSER_MODULE=/path/to/mara.wasm \
    cargo nextest run --locked --package mara --test hosts
  ```

  The suite puts `MARA_BIN` beside the addon, compares both hosts with it, and serves the module with the workers and the Soufflé of this checkout's browser package. On 2026-12-28, nine of its ten tests passed with the published 0.4.1-rc.5. `library_daemon` failed, because it needs the test hooks. With 0.4.0, three failed for its addon and four for its module.
- To compare its speed and memory with those of the Rust version, use [`dev benchmark cli`](performance.mara.md#compare-executables). For the Node addon and the browser module, use [`dev benchmark addon` and `dev benchmark browser`](performance.mara.md#compare-addons-and-browser-modules).
- The cases `wording/` hold the messages of the TOML library, and `markdown/` generated documents, on which a parser of another library can differ.

### Build the native libraries of the port

[`scripts/native/build.sh`](../scripts/native/build.sh) builds tree-sitter with Wasmtime, curl and OpenSSL as static libraries for the Blood executable, against glibc 2.35 as [ADR-PORT-TARGETS](#01MAYRBG0ENF3N7S5X619BR20H) requires. It cross-compiles both targets on one machine:

```sh
dev exec scripts/native/build.sh x64
dev exec scripts/native/build.sh arm64
BLOOD_CC="$PWD/target/native/x64/bin/clang" scripts/blood build ENTRY --release \
  --target x86_64-unknown-linux-gnu -o ../target/OUTPUT
```

`scripts/blood program release` links the `mara` executable itself with the same compiler.

- Each build writes `target/native/<target>/` and prints the path of its `bin/clang`. Use that compiler as `BLOOD_CC`. It selects the headers, the libraries and the C library of Ubuntu 22.04. You can move the directory as a whole, and the script can continue a moved or copied build.
- The build needs Cargo and rustc of `rust-toolchain.toml`, Node, Clang, LLD, `llvm-ar`, `llvm-ranlib`, CMake, Make, Perl, curl, jq, tar, xz and zstd. The first build needs the network.
- A part is not built again while its inputs are the same and everything that it wrote is unchanged: files, links with their targets, and permissions. Builds of one target in one checkout take turns, and the two targets can build at once. `bin/clang` is missing until every part is built, so no program can link an unfinished build. Run the script again after a failure or an interruption.

**Pins.** [`sources.tsv`](../scripts/native/sources.tsv) holds the URL and SHA-256 of each archive. The build downloads these archives and the crates of `Cargo.lock` to `${XDG_CACHE_HOME:-~/.cache}/mara-build/native/`, checks the checksum of each before it unpacks it, also when it was already there, and stops on a mismatch. It unpacks the crates into `target/native/<target>/work/` and gives Cargo no other source, so an altered crate in `~/.cargo/registry/` cannot reach the libraries.

**Settings.** The script decides everything that can change the code. It keeps only `PATH`, `HOME`, `TMPDIR`, `XDG_CACHE_HOME`, `RUSTUP_HOME`, `JOBS` and the variables of a proxy from the environment, so flags such as `CFLAGS` and `RUSTFLAGS` have no effect. It also ignores Cargo's and Clang's configuration files. `JOBS` limits the jobs of each part, and is the number of processors by default.

| Source | Version | Pinned in |
| --- | --- | --- |
| tree-sitter, Wasmtime, Cranelift | 0.27.2, 48.0.8, 0.135.8 | `Cargo.lock`, as for the Rust build |
| curl | 8.24.0 | `sources.tsv` |
| OpenSSL | 3.5.10 | `sources.tsv` |
| Rust standard library for the target | 1.100.0, the version of `rust-toolchain.toml` | `sources.tsv` |
| glibc, libgcc and kernel headers of Ubuntu 22.04 | 2.35-0ubuntu3.20, 11.4.0-1ubuntu1~22.04.5, 5.15.0-217.227 | `sources.tsv` |

The compilers and build tools of the machine are not pinned. When you change the Rust toolchain, update `rust-std` and the `std-*.crate` rows of `sources.tsv` with it. The build refuses a `rust-std` of another version or commit.

**Checks.** `dev verify native` builds both targets and runs programs that link the libraries in the stock Ubuntu 22.04, arm64 under QEMU. They parse a source with every pinned grammar and check the certificate and host name of TLS servers. Programs with relative relocations, for a newer glibc or for a newer CPU must fail, and so must a build with a changed source or crate archive. A lost or changed output must come back, and a moved build must not read the original checkout. A build that is copied to the place of the other target must not pass as that target. A second x64 build, among settings such as `CFLAGS` and in another directory, must give the same files. The check also needs Blood, Soufflé, OpenSSL, a glibc above 2.35, rootless Podman and QEMU's static user emulation with the binfmt entry of the other target. It does not show that an arm64 kernel accepts the executable. [`scripts/native/check-elf.sh`](../scripts/native/check-elf.sh) checks one program without running it.

**Audit scope.** curl and OpenSSL have been audited, but no audit covers the exact versions that Mara links.

| Library | Audits | Not covered |
| --- | --- | --- |
| curl 8.24.0 | [Cure53 2016, Trail of Bits 2022 and 2024 (HTTP/3), Trail of Bits and AISLE 2026](https://curl.se/docs/audits.html). AISLE examined 8.17.0 up to the 8.23.0 development cycle. | Changes in 8.24.0 |
| OpenSSL 3.5.10 | [Quarkslab, 1.1.1, TLS 1.3 and random numbers](https://ostif.org/the-ostif-and-quarkslab-audit-of-openssl-is-complete/). [Trail of Bits, 3.1.2, libcrypto only](https://openssl-library.org/post/2024-05-02-ostif/). | Changes since those versions, and `libssl` of the 3.x releases |

The libraries hold no root certificates and read no `openssl.cnf`. curl speaks HTTP/1.1 over `http` and `https` alone, with TLS 1.2 or 1.3. The program has to supply the roots.

**Licenses.** A package with a program that links these libraries must carry every file of `target/native/<target>/licenses/`: 12 files, 1.9 MB. `pack.mjs` does not collect them yet, because it packs the Rust build.

| Files | Texts |
| --- | --- |
| `crates.txt` | The 115 crates resolved for tree-sitter and Wasmtime |
| `curl.txt`, `openssl.txt` | From the pinned archives |
| `rust-*` | The Rust standard library, with four crates that its own notices leave out |
| `gcc-*`, `glibc.txt` | libgcc with the GCC Runtime Library Exception 3.1, and the start code and static part of the C library |

---

<a id="01MAYBZGPH9R19GWBBYAW04QP7"></a>

### Hold a port to the suites and to a published release

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-CHECKS |
| Status | Accepted |
| Enforcement | Behavioral |

- **Decision** Run the suites that start `mara` against any executable, and compare its output and files with a pinned published release. The suites prove the requirements, and the comparison finds what no test asserts.
- **Decision** Take each expected value from the release. Its package has a checksum, needs no build and is what users run.
- **Decision** Move the pin in a change of its own that gives the reason for each case that it changes. Keep `dev verify cli` out of `dev checks`, because `main` may differ from the last release on purpose.
- **Rejected** Recorded outputs in the repository. They would be refreshed from the candidate sooner or later.
- **Rejected** A second test suite for the port. The two would drift apart, and the first already starts the executable as users do.

---

### Merge without the latest `main`

The `Protect main` ruleset requires both architecture checks and a squash merge. It does not require an up-to-date branch. A pull request with squash auto-merge merges when its checks pass and it has no conflict, even if `main` moved after the checks started.

Two pull requests can pass separately and still break `main` together. For example, one deletes a Mara item while the other adds a link to it. The full CI run on `main` detects the failure after the merge. The agent that followed the pull request [fixes or reverts the cause](../AGENTS.md#git--hand-in). A [release](#release-workflow) needs a passing full run of the code that it publishes.

## Release workflow

Run `dev release apply` (with `--pre rc` for a prerelease) to update the workspace version in `Cargo.toml` and `Cargo.lock` in one commit for the release pull request. `main` may carry the next version before its release, so that a development build reports a version no published package has. Until that release, Prepare accepts a live dispatch on `main`, and only the approval of the `release` environment stops it from publishing. Use a clean checkout of that commit, including `docs/`. Pack only tracked regular docs with UTF-8 names and no line breaks. Extra files, even ignored files, or modified content fail the package check.

```sh
dev pack-dispatcher
dev pack-native
dev verify-install
```

Use the default `target/` for the browser build. Leave `CARGO_BUILD_TARGET` and Cargo's `build.target` unset for native builds. The verifier installs the tarballs in `dist/npm` and runs with Chromium and no compiler on the runtime path. For a published version, use `--registry=<version>` at that commit. Both write the [Vitest report](results.mara.md#match-vitest-cases-to-linked-tests) to `dist/verify-install.json`.

Before publication, [measure wall time on omahawk](performance.mara.md#measure-wall-time-on-omahawk) at the exact `main` commit you plan to release, or before the merge at a commit that differs from it only in `.zban/`. Record the commit SHA and the results in the zban issue for that release.

1. Dispatch `.github/workflows/release.yml` with `dry_run` enabled by default. The version comes from Cargo and must be SemVer without build metadata. Prereleases publish under `next` and stable versions under `latest` (or `old` if that dist-tag is already on a higher version). Prepare allows a version that already has a tag or npm publication so a stopped release can be resumed.
2. The dispatcher build, both Linux builds and the grammar catalog check start together. On each platform, Verify install runs the installation checks on the two finished packages and records their checksums. Dry run waits for both Verify install jobs and for the grammar catalog check, stages the verified tarballs and `SHA256SUMS` in `dist/npm`, and runs `dev release publish --dry-run` on `main`. Verify both Linux builds, package contents, SHA-256 checksums, installation, the `dev` dry run output, and the grammar catalog check. That check downloads every built-in grammar from its real repository, compares it with its pins, and resolves a sample marker. The workflow does not run CI. Before publication, require passing CI on the same `main` commit. If that commit changes only `.zban/`, also require the passing full run of the last commit that changes anything else, which `git log -1 --format=%H -- . ':!.zban'` prints.
3. Only a live dispatch on `main` publishes, after one approval of the `release` environment. When a dry run on `main` passed on the same commit and GitHub still has its packages, the live run publishes those packages and skips the builds. Otherwise it is a full run: it passes step 2 on its own commit before it publishes. Prepare prints which of the two it is, with the link of the dry run. A failed lookup stops the run. Publish stages the verified tarballs and `SHA256SUMS` in `dist/npm` and runs `dev release publish`, which pushes the plain `v<version>` tag, publishes the native packages and then the dispatcher to npm through `dev-npm` with Trusted Publishing, and creates the GitHub release with its commit-based notes (including chores and tests), tarballs and `SHA256SUMS`.
4. Registry checks on both platforms run after Publish: they run `npx --yes --ignore-scripts @convesoft/mara@<version> --version` and full install verification against the published version. A failure fails the workflow, though the tag, npm packages and GitHub release are already public.

For a partial publication, rerun failed jobs in the same run with the original artifacts. The rerun keeps the chosen dry run, so do not rerun jobs of that dry run until the release is complete. Once new artifacts replace the recorded ones, the live run fails, and a partial publication can no longer continue. `dev release publish` resumes from the existing tag, skips npm versions that match by checksum, refuses mismatched content or a tag on another commit, and completes the GitHub release once all assets are uploaded.

## Requirements

---

<a id="01M7BF6GWPMWDV4VT1BA7NEZYN"></a>

### Install and run without a toolchain

| Type | Requirement |
| --- | --- |
| ID | REQ-RUN-WITHOUT-TOOLCHAIN |
| Status | Accepted |

On each native platform that [Packages](#packages) lists for a published version, `npx @convesoft/mara@<version>` runs the CLI, the MCP server, the daemon and rule evaluation with no Rust toolchain, no C++ compiler, no separately installed Soufflé and no npm lifecycle script.

---

## Open questions

- Can we build the pinned Soufflé for macOS arm64 in a later release (mara-ag4ees)?

---

<a id="01MAYFF7QE7MYQJB0Z4A9X4YJ6"></a>

### Move the Node addon and the browser module after the executable

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-HOSTS |
| Status | Accepted |

- **Decision** A port to Blood replaces the Node addon and the browser module too, after its executable passes [the checks of a port](#check-a-port). Until then both stay built from the Rust code. The maintainer decided this on 2026-12-28.
- **Decision** Hold each to the Rust one by its interface: the answers and times of [`dev benchmark addon` and `dev benchmark browser`](performance.mara.md#compare-addons-and-browser-modules), and the suite `hosts` with `MARA_NODE_ADDON` and `MARA_BROWSER_MODULE`.
- **Rejected** Leaving them in Rust for good. The engine would be maintained twice, and the two could answer differently.
- **Rejected** Moving them together with the executable. Both embed the same engine, so its faults are easier to find in the executable, which has the most checks.

---

<a id="01MAYKGQDFA1GVMKB94S6F60V5"></a>

### Load the pinned grammars through tree-sitter and Wasmtime in a port

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-GRAMMARS |
| Status | Accepted |

- **Decision** A port to Blood calls the C libraries of tree-sitter and Wasmtime through FFI, and loads the same pinned `.wasm` grammars and queries as the Rust code. The maintainer decided this on 2026-12-28.
- **Decision** The port evaluates the text predicates of the queries itself, as the Rust binding of tree-sitter does now, because the C library does not.
- **Decision** The port keeps the checksum of each grammar, the check of its functions, and the limits after which Mara abandons a grammar that does not answer. The prototype has none of these. Try abandoning a grammar first, because a damaged grammar hung the prototype.
- **Why** A prototype on Linux x86-64 loaded all 13 pinned grammars unchanged. Its output was identical to that of Mara's grammar code on 4,581 source files. Its source is on the branch `prototype/blood-grammars`, which is not merged.
- **Rejected** Blood's own `pkg/tree_sitter`. At v0.0.25 it needs tables extracted ahead of time, does not recover from syntax errors at minimum cost, and runs no external scanner except JavaScript's.

---

<a id="01MAYP88E25197373N1TXPXJBZ"></a>

### Pin the Rust reference and the Blood toolchain together

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-BASELINE |
| Status | Accepted |

- **Decision** Compare the port with Rust commit `c63a054709494004ba9bb2103f51ac964e3f06cd`. Track each subsequent Rust change through the commit under test. Keep the [published reference](#01MAYBZGPH9R19GWBBYAW04QP7) for `dev verify cli` too.
- **Decision** Pin Blood 0.0.25. Move the compiler, the [grammar](code.mara.md#01MAT8H4B6EN04Y2RP8PXNRWZX) and the [report reader](results.mara.md#01MAT8N0R7FFFXJX81AAQNN79Q) together. Check the same sources and reports before accepting another release.
- **Why** Blood can change syntax and reports between releases. A different parser can hide a test even when the compiler runs it.

---

<a id="01MAYP88EKQT7PWJBYHF256WB1"></a>

### Require both Linux restrictions in the Blood executable

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-SANDBOX |
| Status | Accepted |

- **Decision** Call the Linux interfaces through FFI. Apply [Landlock and seccomp](rules/decisions.mara.md#01M7K4XZPESXME0JGJMP2CAXPS) before starting Soufflé. If either fails, [refuse evaluation](rules/decisions.mara.md#01M7K4XZRS4DDAREPZSWC0WZF7) and name the step.
- **Decision** Exercise the restrictions through the executable on Linux x64 and arm64. Check both a successful evaluation and a refused start.
- **Decision** Until the executable evaluates programs, the [Blood launcher workflow](../.github/workflows/blood-launcher.yml) runs the launcher's tests with the real Soufflé on native x64 and arm64 kernels. It pins Blood and Clang, and rejects a cached report or one from another architecture. `dev blood test` needs Soufflé and `cc` for these tests.
- **Rejected** Relying on the Rust unit tests alone. They run the Rust setup even when `MARA_BIN` names a different executable.

---

<a id="01MAYP88EZXKDCWP1EFCPF1RH5"></a>

### Use Blood’s BLAKE3 and an audited C library for TLS

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-LIBRARIES |
| Status | Accepted |

- **Decision** Use `std.hash.Blake3` from Blood 0.0.25 for every BLAKE3 digest. The maintainer accepted this implementation after reading its [unaudited status](https://github.com/anomalyco/blood/blob/v0.0.25/std/hash.blood#L1-L2). This exception applies only to BLAKE3.
- **Decision** Preserve every digest input, byte, length, spelling and comparison. Verify the checksum of each grammar and query before using the bytes. A failed verification must leave the project and cache unchanged. Check official vectors, the Rust results, real pins and refusals on every target.
- **Decision** Call an audited C implementation of TLS through FFI. Record the library versions and code the audits cover. Check certificate and host identity. Keep the existing download limits and refusal behavior.
- **Rejected** Blood's TLS implementation. The maintainer's approval did not extend to it. Passing test vectors establishes compatibility only.

---

<a id="01MAYP88FBNBSZQ5QSV6HVH908"></a>

### Allow a change only to the wording of a library message

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-PARITY |
| Status | Accepted |

- **Decision** Review differences in library diagnostics case by case. Record both messages and the reason each change is harmless. Preserve Mara's diagnostic codes, locations, exit status and structured results.
- **Decision** Require identical items, links and written bytes, including Markdown and TOML outside the edited spans. Keep the [existing comparison](#01MAYBZGPH9R19GWBBYAW04QP7) and inspect every difference.
- **Decision** Compare the complete case list, including [the command that remains in Rust](migration.mara.md#01MAZ0CWMY8XPPYNPQ1QR0NDFP). Identify where its absence changes a listing, instructions or an attempted invocation. Keep every other assertion in the same case.
- **Rejected** Skipping a group of reference cases. A different parser can accept the same input but attach a link to another item.

---

<a id="01MAYP88FPTNYVCFZZHSN44D4Z"></a>

### Keep test hooks out of the release build

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-HOOKS |
| Status | Accepted |

- **Decision** Provide the hooks in `crates/mara/src/hooks.rs` only in the Blood test build. Keep the same `--debug-stats` counters and work limits in the port.
- **Why** The [pause points](authoring/writes.mara.md#01M7FCGJEWJ4EG946TYEVJAMW1) let the suites stop a real writer at a specific step. The counters distinguish a repeated scan from a slow machine.
- **Rejected** Enabling test hooks in the release through an environment variable. A caller could stall a writer or change what Mara loads.

---

<a id="01MAYP88G1TA7MKETNBKJ0ZA8C"></a>

### Account for checks that still execute Rust

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-PROOF |
| Status | Accepted |

- **Decision** List each contract that only Rust checks at the pinned revision. For every shared contract, name the replacement check and record its result on the same Blood revision as the other suites. Keep [conversion](migration.mara.md#01MAZ0CWMY8XPPYNPQ1QR0NDFP) results with Rust. An assertion about shared behavior still needs Blood evidence even when the test also exercises conversion.
- **Decision** Test through the executable when the effect is observable there. Test the pure engine on in-memory inputs for the remaining behavior. Replace a compiler guarantee with a check of the same restriction.
- **Rejected** Treating every pass under `MARA_BIN` as evidence for Blood. The unit tests and the suites of `mara-engine` and `mara-in-process` still call Rust.

---

<a id="01MAYP88GE8EZPF2KG5SNMBHGW"></a>

### Resolve ambiguous Blood results before counting them

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-EVIDENCE |
| Status | Accepted |

- **Decision** Fix `mara-sryn9a` before counting Blood results as proof. A case that names several possible Blood tests cannot prove one because the scan missed the others.
- **Why** The [report reader](results.mara.md#01MAT8N0R7FFFXJX81AAQNN79Q) can find a test outside the indexed files or on a line the grammar missed. A single matching declaration then gives a false pass.
- **Rejected** Counting a green report without checking which declarations it proves.

---

<a id="01MAYP88GYP91284RCTY0A0042"></a>

### Keep the behavior of a Rust dependency when replacing it

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-TOOLS |
| Status | Accepted |

- **Decision** A Blood implementation may replace a library or tool named in a Rust decision. Record the replacement and the check that demonstrates the same behavior and safety. Keep the Rust decision in effect for the Rust build.
- **Decision** Preserve public and persisted formats, crash safety, checksums and the sandbox. Refer any exception beyond [library message wording](#01MAYP88FBNBSZQ5QSV6HVH908) to the maintainer.
- **Rejected** Retiring a Rust decision when a port first builds. Rust remains in use until the maintainer decides to switch.

---

<a id="01MAYRB8KK0Z4AX5R64DZPRGNS"></a>

### Keep file access outside the Blood engine

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-ENGINE |
| Status | Accepted |

- **Decision** Give the engine a snapshot of supplied paths, bytes, errors and file identities. Pass in time, random values and the results of external calls. Return typed answers, diagnostics, work counts and ordered write plans. Keep the engine free of host capabilities and FFI. Check its dependencies and its WebAssembly imports.
- **Decision** Run most new tests over file values in memory. Keep the cases that need processes, file permissions, races, deadlines or actual artifacts in a small host suite.
- **Why** A second unchanged run cached all four file-map cases in the trial. Neither in-memory system service cached its three cases. An empty capability list alone also let callers supply effects.

---

<a id="01MAYRBFPXHY8BNN5V91Z0PP6N"></a>

### Group cycles by the first edge, independently of component numbers

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-GRAPH |
| Status | Accepted |

- **Decision** Use the [pinned graph package](https://github.com/anomalyco/blood/tree/v0.0.25/pkg/graph) for relation cycles and recursive rule plans. Give just the nodes in the graph consecutive numbers after checking the width. Compute strongly connected components without recursion.
- **Decision** Count the original nodes and edges. Visit the edges again in input order to report the same items and lines, regardless of component numbers.
- **Rejected** Sorting by component number. Changing only node numbers changed the numbering of 2,830 of 3,010 trial graphs. Using the original order kept the answers identical in native code and WebAssembly.

---

<a id="01MAYWWPTFYHVNPYA8NMYV6RA8"></a>

### Keep the engine’s JSON bytes distinct from the host envelopes

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-JSON |
| Status | Accepted |

- **Decision** Share a pure Blood reader for JSON values across the hosts and [engine](#01MAYRB8KK0Z4AX5R64DZPRGNS). Match the pinned Rust reader on key order, repeated keys, numbers, invalid input, the nesting limit and source locations. Keep the protocol and operation checks at their respective boundaries.
- **Decision** Use Blood’s standard JSON writer for envelopes where it produces the same bytes as Rust. For engine output, preserve the order of fields, backspace as `\u0008` and form feed as `\u000c`. Count the bytes the engine writes when dividing results into pages. In MCP, encode that page as the text inside the JSON response.
- **Why** A reader that retains every key can change the value of an argument. Using `\b` and `\f` in the engine changes the number of records that fit on a page. Either change can alter the answer even if both strings parse as JSON.

---

<a id="01MAYWWPVYKAC1RQ489MX70VBZ"></a>

### Preserve the three ways Mara compares Unicode text

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-TEXT |
| Status | Accepted |

- **Decision** Use the Unicode 18.0.0 tables of the [reference build](#01MAYP88E25197373N1TXPXJBZ) in pure Blood. Keep the data sources, their checksums, licenses and generation steps together. Keep source ranges in bytes of the original text.
- **Decision** Lowercase each search word in isolation. For a `folded` fact, lowercase the supplied text and then normalize it to NFC. Compare Markdown reference and footnote labels by full case folding without NFC. Preserve Unicode white space where Rust uses it to find a boundary.
- **Why** Context changes the final sigma in a Greek word. NFC can change byte lengths. The full fold of U+1DF95 is `ss`, while the simple fold is `ß`. A reader using only the simple fold lost a link and a footnote reference to definitions with `SS`.

---

<a id="01MAYRBFQHWDJT5Z7A09BBGSTG"></a>

### Edit the original Markdown and TOML bytes

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-SPANS |
| Status | Accepted |

- **Decision** Read Markdown in Blood with source ranges for tables, links, references, notes and HTML. Keep the Rust parser as a comparison during the port.
- **Decision** Read TOML with a port of the Rust reader that Mara locks, in the package `tomlread`, with its licenses. It gives the same values, ranges, first error and wording as the reference.
- **Decision** Keep all bytes outside the selected edits. Check ownership before the change, then read the result and compare it with the requested change before writing. Follow the Rust order of checks and file replacements. A replacement keeps the mode. Other hard links retain the old contents. Leave untouched files and their metadata alone.
- **Rejected** Editing the output of a generic renderer. The Markdown package changed which links Mara found. The TOML setter changed comments and indentation and accepted forms that Mara refuses.
- **Rejected** The ranges of Blood's own [TOML package](https://github.com/anomalyco/blood/tree/v0.0.25/pkg/toml). It gave another answer than the reference for 16,851 of 49,287 generated files.

---

<a id="01MAYRBG0ENF3N7S5X619BR20H"></a>

### Check the Linux loader as well as symbol versions

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-TARGETS |
| Status | Accepted |

- **Decision** Build both Linux targets against glibc 2.35 with a baseline CPU, static libgcc and `BLOOD_NO_RELR=1`. Check the loader, architecture, shared dependencies, symbol versions and relocation tags. Run the resulting binaries on both architectures at that floor.
- **Rejected** Looking only at the largest numbered symbol. An x64 control needed no symbol later than `GLIBC_2.34`, yet the 2.35 loader refused `GLIBC_ABI_DT_RELR`.
- **Rejected** Counting a skipped kernel check in user-mode emulation. The trial reported no Landlock there. The same arm64 program ran with the required restrictions in full system guests.

---

<a id="01MAYRBG0Y634VE2YMJTGJT4R8"></a>

### Bind proof to the source and artifact that ran

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-REPORTS |
| Status | Accepted |

- **Decision** Capture the clean Git tree, evaluated Blood source and dependencies, compiler, profile, target, artifact digests and fresh report together. Compare the source, generated sources and artifacts again at the end of the same run, before crediting a result. All artifacts of a run come from the same evaluated source.
- **Decision** Never credit saved evidence. Run again instead. Each run writes a new directory and changes none of an earlier run. For a test with an old passing report and new failing source, refuse the old report.
- **Decision** Count an integration test only if its declaration is on exactly the line, and in the file, that the compiler recorded in the test binary of the build that ran it, and the name of the test follows a `fn` there. Refuse a result from any other place, such as a test that a macro makes under the name of a declaration that this build disables. That another build has the declaration there does not count. Neither a matching name nor Cargo's list of input files shows that a build has the test, because a test can embed a source file as text.
- **Decision** Build the tests once, remove the `mara` that Cargo built beside them, and start them without Cargo. Refuse a build whose `debug_assertions`, `overflow_checks` or `opt_level`, as Cargo reports them, are not the defaults of its profile. In a full proof, each integration test that verifies a Mara item must run in some suite.
- **Decision** Cargo and nextest read no configuration of the user, of a directory above or of the source. Start both in `/`, stop if it holds `.cargo`, and take Cargo and the compiler from the toolchain that `rust-toolchain.toml` pins. Give Cargo a home made for the run, with only the index of the user's registries and the crates of `Cargo.lock` whose checksum is right. Its builds also use that home for the configuration of Git. Give nextest a configuration that the command writes: the place of the report, and every thread for the test that measures time, as in the repository's own. So a run compiles all dependencies again. Refuse a source with a configuration of Cargo, because it could not take effect. A test puts invalid files where both tools look, and a run that opened one would fail.
- **Decision** Write only below directories that the run made. A write or removal of the command in its copy of the source refuses a link and a path that leads outside. Builds, npm, Mara and Blood write there too, so refuse a source with a link that leads to no file of it, and one that holds `target`.
- **Decision** Accept no argument of a command in the settings of a run, [`reference/blood-evidence.json`](../reference/blood-evidence.json). An artifact names only its `program` or `module`, and a suite only what it `needs`, its `filter` and whether it runs `ignored` tests. The command derives profiles, targets and file names and refuses every other setting. Checks of free arguments missed a second `--target-dir` and a second profile.
- **Decision** Repeat the tests that prove contracts without the artifacts, and then on substitutes that load with the same exported functions and answer nothing. The functions of a substitute WebAssembly module have the signatures of the real ones, which a test can read without a call. A test that passes either way proves nothing.
- **Decision** Each npm package given to a run must hold an artifact of that run, as a regular file and not through a link.
- **Decision** Leave to review what these controls cannot show. A test that fails on the substitutes needs an answer of some artifact, but maybe not for each assertion, nor of each artifact it is given. It can still take a result from the Rust library in its own process, or from another Rust build that it finds by itself.
- **Decision** Record separate test and release executables, the addon and the browser module at one commit. Select the test build for controlled failures and the release build for timings, absence of hooks and the release comparison. Exercise the assembled npm package too.
- **Rejected** Refusing or overriding one setting of Cargo or nextest after another. After four rounds, an `[env]` table, a runner, a compiler from an included file, and nextest's extra arguments and scripts still let a broken candidate pass, and a path of a report replaced a file of the user.
- **Rejected** Relying on the candidate label or on Blood's head and generation. A trial changed one function, kept the same head and generation in the reports, and passed the gate by labeling the older report with the newer commit.
- **Rejected** Searching the tests for `CARGO_BIN_EXE_mara`. The host tests use it to find the directory of the build, and a test can find the executable without it.
- **Rejected** A command that judges saved evidence again. It repeated the judging of a run, had to guard and replace saved files, and caused most defects that four reviews found.

---

<a id="01MAYRBG1H2WQ4ZBJ13R8H1R9V"></a>

### Keep a failed call from affecting the next one

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-CALLS |
| Status | Accepted |

- **Decision** Keep ownership of resources in a supervisor while a request works on private data. Confirm completion before publishing a result. Keep fallible work outside locks shared with other requests. Reap children and close descriptors after success, cancellation, timeout or failure.
- **Decision** Open no file and start no process in a step. A trap runs no `defer`, so what a step opened would stay open until the process ends. The supervisor opens it and passes its bytes to the step.
- **Decision** Treat a callback as failed until it marks its answer complete. A zero value returned across a foreign call can also mean the callback trapped.
- **Decision** Build the program as a Blood static library below a small C `main`, [as the workspace does](#01MAYTN4TGFE3ZKBQ253D0108J). Run fallible work in an exported step that Blood calls through C. Blood 0.0.25 contains a trap only in an exported call of a library. In the trial, an executable that called its own export did not link or ended at the first trap.
- **Accepted limit** A failed step can lose the heap that it held. A step that held 1,000 strings of 100 bytes lost 169 KB each time. A trap is a defect of Mara, so the servers do not restart after a number of failures. A broken contract also prints a line that starts with `blood blame:` on standard error. Exhausting the stack ends the process, as it does in Rust. The depth limits of each parser keep input from reaching it.
- **Rejected** Catching a trap only at the outermost export. A trapped owner left a mutex unusable. A read callback that stopped early let a partial parse look complete.

---

<a id="01MAYRBG21WC7AXM0AGHE6Y6RX"></a>

### Keep Mara’s protocol choices when replacing the Rust MCP server

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-MCP |
| Status | Accepted |

- **Decision** In the Blood executable, use the framing and JSON primitives that match the [Rust server](hosts.mara.md#01M7J0N6M9GKB113E35X5QPTZY). Keep Mara’s negotiation, tool definitions, request validation, cancellation and response ordering. Read new messages while a handler is busy.
- **Decision** Preserve older protocol revisions, including `2024-11-05` and `2025-03-26`. For `ping` and `tools/list`, accept omitted parameters, `null` and an empty object as the reference does.
- **Decision** Answer messages that arrive at once in the order of their lines, one answer for each request. This includes a broken message and an ID that is still in use. Only tool calls, which run at once, can answer later. The Rust server can send the error for a broken message before earlier answers, and it loses an answer when an ID repeats. The maintainer approved this difference on 2026-12-29.
- **Decision** Leave out two defects of the library in Rust. The version that a handshake settled stays when a later handshake asks for an unknown one. A canceled call never answers, also when its ID is used again.
- **Rejected** Passing every message straight to the pinned MCP session. It refused both of those versions and rejected the two requests with `null` parameters.

---

<a id="01MAYRBG2NC0940909E92AJBWP"></a>

### Preserve the grammar client’s trust and refusal rules

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-FETCH |
| Status | Accepted |

- **Decision** Replace the Rust download client in the port with a C transport through FFI, subject to the [audit requirement](#01MAYP88EZXKDCWP1EFCPF1RH5). Keep the root set, peer and hostname verification, proxy matching, URL behavior, redirect rules, byte bounds, deadline start points and checksum order. Give the engine only verified bytes.
- **Rejected** Taking the trial client's defaults. Its connection limit included name resolution and it did not match a wildcard in `NO_PROXY` as the reference does.

---

<a id="01MAYRBG39TF5WZZKXTGRNW6VN"></a>

### Keep the host interfaces independent of the Rust build tools

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-ABI |
| Status | Accepted |

- **Decision** After the executable passes, use Blood exports and a small Node-API adapter in place of the Cargo and napi-rs build. Keep the same module name, declarations, messages and memory ownership. Check failures on the calling thread.
- **Decision** After the addon passes, build the existing browser ABI with Blood and a freestanding host adapter. Keep the existing clock and random imports separate from the import-free engine check. The native file timestamp window does not apply to a browser workspace with its own logical clock.
- **Rejected** Linking native host services into the browser engine. A trial asked the WebAssembly linker for `getentropy`. The two explicit browser imports suffice.

---

<a id="01MAYSHT3EE2EFQ3Y0Z049VESM"></a>

### Keep the Rust reference intact when a defect contradicts a contract

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-REFERENCE-DEFECTS |
| Status | Accepted |

- **Decision** Leave the Rust implementation and its tests unchanged. When the pinned build demonstrably violates a Mara contract, reproduce the defect on a disposable project and check the Blood result against that contract. Keep both results and the regression case. Keep all existing suites, limits and comparisons.
- **Decision** A final UTF-8 character may occupy several bytes. An otherwise permitted item deletion must remove the intended range without panicking or changing any unrelated byte. Keep all checks for incoming references and for changes during the edit.
- **Decision** Keep the interrupted conversion cases as evidence about Rust. The maintainer has kept [project conversion in Rust alone](migration.mara.md#01MAZ0CWMY8XPPYNPQ1QR0NDFP). No Blood recovery changes or report entries are required.
- **Rejected** Fixing the Rust reference first or accepting the loss of a relation to match a successful Rust exit. The reference remains available for comparison. An unexplained difference still needs [review](#01MAYP88FBNBSZQ5QSV6HVH908).

---

<a id="01MB10F395YNR45R25EBQC6WYX"></a>

### Let Blood differ from Rust where the maintainer chose another behavior

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-APPROVED-DIFFERENCES |
| Status | Accepted |

- **Decision** The maintainer settled seven open questions about Mara's behavior on 2026-12-29 for the Blood build alone. Rust and its tests stay unchanged. For these questions the comparison expects only the differences below and states both answers. Differences that other items allow keep their own rules. The change that builds a behavior also describes it on its page.
- **Decision** Input whose type cannot be determined: report `io-error` at a directory entry where an input could be, at line 1. Where a pattern for code could match the entry or a path below it, count it as code that may be missing, so a rename or deletion can be refused (mara-vh5nxn).
- **Decision** Output that cannot be written: print `cannot write the output` with the cause on standard error. Exit with 1 where the status would have been 0, and keep 1 and 2. A closed pipe stays silent and keeps its status. The files of an edit may already be on disk (mara-ej5yqc).
- **Decision** Proxy variable that is not UTF-8: refuse the fetch with `fetch-failed` before any connection. An absent or empty variable stays ignored (mara-56dyfj).
- **Decision** Connection of `daemon stop` that closes without an answer: check for at most 10 s that the daemon has ended, then fail with `io-error` (mara-cxa3hz).
- **Decision** Vitest `message` of a file: count every value other than an empty text, null or an absent one as an error of the file (mara-ac7v7t).
- **Decision** Soufflé messages that cannot be read: name the time or output-size limit that stopped the run. Do not say that Soufflé aborted when only its messages could not be read (mara-0m22v6).
- **Decision** Metadata that `project init` cannot read: name the cause, and keep `is not a directory` for a path that is another kind of file (mara-r12x8t).
- **Rejected** Changing the Rust build too. The maintainer fixes no defect there, and an unchanged reference keeps the comparison simple.

---

<a id="01MAYTN4TGFE3ZKBQ253D0108J"></a>

### Give each checkout a Blood store and two native entry points

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-WORKSPACE |
| Status | Accepted |

- **Decision** Pin the [compiler](#01MAYP88E25197373N1TXPXJBZ) and declare the packages in `blood/workspace.blood`. Generate the version constant from the workspace version in `Cargo.toml`. Run the compiler through `scripts/blood`, which uses a separate store outside each checkout. Check its owner before use. Lock package dependencies at the compiler revision and use the frozen lock for builds and tests.
- **Decision** Use `dev blood build` for `target/blood/debug/mara` with [test hooks](#01MAYP88FPTNYVCFZZHSN44D4Z) and `dev blood release` for `target/blood/release/mara` without them. Keep `dev build` and the installed executable on Rust. Run `dev blood check` and `dev blood test` for the workspace. Exercise the compiler pin, version, stores and entry points with `dev verify blood`.
- **Decision** Both commands run `scripts/blood program`. It builds the namespace `mara.debug` or `mara.release` as a static library with a generated header and links it with Clang below `blood/mara/host.c`, so that [a failed request ends alone](#01MAYRBG1H2WQ4ZBJ13R8H1R9V). The C program passes the arguments byte for byte. A trap outside a request ends the program with status 101 and its reason.
- **Decision** At build time, `scripts/blood` uses Node.js to generate `blood/mara/resources.blood` from the guide, catalog, reporter profiles, grammar queries and project templates that Rust ships. Take the template order from the Rust writer. Rebuild a missing or stale file and stop on incomplete input. Run `dev verify blood` to check the bytes, order and guide rendering, including [legacy projects](migration.mara.md#01MAZ0CWMY8XPPYNPQ1QR0NDFP). Checks that edit a workspace copy its source inputs and generate the files again in the copy.
- **Rejected** Sharing a store across worktrees. Blood 0.0.25 can warn and then evaluate the file from the first checkout. Two branches with different sources can appear to pass the same test.
