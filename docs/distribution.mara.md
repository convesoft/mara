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
| `pnpm nx run cargo-workspace:souffle` | `target/souffle-2.5/souffle` and its licence |
| `pnpm nx run cargo-workspace:souffle-wasm` | `target/souffle-2.5-wasm/` with `souffle.js`, `souffle.wasm`, and the licence |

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

For a WebAssembly build, install the Emscripten SDK pinned in `scripts/build-souffle-wasm.sh` outside the checkout. Put `upstream/emscripten` on `PATH` for the build.

Both scripts smoke test existing outputs before reuse. The WebAssembly script rebuilds if `souffle-emscripten.patch.sha256` beside the module is missing or differs from the SHA-256 of `scripts/souffle-emscripten.patch`. To reuse a build, the WebAssembly script needs Node and `sha256sum`. The native script still checks for CMake, Bison, a C++ compiler and its other tools except Flex.

Native execution looks for `souffle` beside the executable or addon. The browser package ships the module and loader. The checksum stays in the build directory.

---

<a id="01M9X8KK02SHJE8MXZNZWX16JG"></a>

### Build both hosts with the same proof formatter

| Type | Decision |
| --- | --- |
| ID | ADR-SHARED-SOUFFLE-PATCH |
| Status | Accepted |
| Justifies | [REQ-SAME-RESULT-ON-EVERY-HOST](engine.mara.md#01M7BF6GXHZNABX9R7NKPNGJNM) |

Both builds need `patch` to apply `scripts/souffle-records.patch` to Soufflé 2.5. The WebAssembly build then applies `scripts/souffle-emscripten.patch`.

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

- `scripts/cached-souffle.sh` copies a matching entry into `target/` when that has no current build. It then runs the build script, which checks the copy as it checks any existing build. It saves a build that passed.
- The key holds the SHA-256 of the build script and of every patch that the build applies. The native key adds the machine architecture. A changed script or patch therefore never finds an older build.
- Each entry lists the SHA-256 of its files. Refuse a copy that differs from the list, because a smoke test can miss damage. Publish an entry with a rename, because several worktrees can build at once.
- Save only a build with its licence, which the native package needs.
- The release workflow restores no cache, so it still builds with its pinned compiler.
- **Rejected** Caching inside the build scripts. Their text is part of the checksum, so the edit would invalidate every existing build and CI's cache keys. A build script that you run directly bypasses the cache.
- **Rejected** Symbolic links to the cache. A rebuild through a link would change Soufflé for every worktree.
- **Rejected** Nx's cache. It belongs to one worktree.

---

## Continuous integration

Each pull request and push to `main` runs [seven jobs](../.github/workflows/checks.yml) in parallel on each of `ubuntu-22.04` and `ubuntu-22.04-arm`: two Hosts jobs, four Native jobs and Release. Each architecture's required check names every one of them and passes only when all succeed. A [test](../packages/mara-npm/tests/ci-jobs.test.ts) fails when a job is missing from the check or a part of the Hosts or Native tests has no job. A newer run cancels a previous run of the same pull request. CI publishes nothing.

| Job | Checks |
| --- | --- |
| Hosts, first | Always validate the project and check zban. On a full run, also run the first part of the tests in the `ci-functional` filter. On any other run, run the selected Nx tests, doctests and integration suites. |
| Hosts, second | On a full run, run the second part of the tests in the `ci-functional` filter and the npm tests. On any other run, work out the scope and end. |
| Native, four jobs | On a full run, run the complement of the `ci-functional` filter, the unit tests of every crate included, but of the performance binary only the tests that the optimized build lacks. Each job runs the tests whose names hash to it, and the first also runs the doctests of the workspace. None exists today. On any other run, work out the scope and end, within 6 s for half of the jobs. |
| Release | Check formatting, lint and types for the affected projects. Check WebAssembly builds and run optimized tests when their inputs change. |

Pushes to `main` run every check in the table for the entire workspace, except that a push that changes only `.zban/` needs only project validation and zban: no test, build or package reads the issues. On PRs, [suite selection](../.github/scripts/integration-scope.sh) compares the proposed merge with its base, counting both sides of renames. Changes under `docs/` and `.zban/` need only project validation and zban. So does a change to `AGENTS.md`, which no test, build or package reads. For the other files, use this table.

| Changed files | Functional tests |
| --- | --- |
| One or more CLI suites under `crates/mara/tests/` | Run those binaries on Hosts. For a changed file of `crates/mara/tests/support/`, run every suite that includes it ([ADR-TEST-SUPPORT-MODULES](decisions.mara.md#01MAQ6TEC3K0DJX05RZMZB11DF)). Only the `hosts` binary needs Chromium. |
| `crates/mara-in-process/tests/` | Select individual tests with nightly coverage. Keep the write pause test in a separate process because it changes the environment. |
| `crates/mara-node/` | Affected Nx projects under `ci-units` and the `library_` host tests, including browser parity |
| npm or browser packages | Affected Nx projects under `ci-units` and all host tests |
| Other crate changes, shared fixtures, a support file that no suite includes or that the change deletes or renames, or mixed categories | On Hosts, the tests that nightly coverage selects in the affected Nx projects, CLI integrations among them, and the debug performance binary whole |
| Any crate manifest or other path outside these categories | Full suites on the Hosts and Native jobs |

For private test edits, check formatting and lint only in the owning crate. Changes to `mara` or `mara-engine` production code require both WebAssembly checks and the `ci` profile of the optimized performance binary. Changes to `mara-wasm` require the WebAssembly checks. Changes to performance tests, their helpers or shared fixtures require the optimized tests. Combine these checks for mixed changes. Run all checks for manifest changes and unrecognized paths.

For affected projects, `ci-affected` selects individual Rust tests using [nightly coverage](../.github/workflows/coverage.yml). At 02:23 UTC, or when started by hand, each architecture takes cargo-affected at commit `c21ef98`, which no release holds yet, from a cache or builds it, and collects a fresh baseline with `llvm-tools`. The baseline holds every test of `ci-affected`, which leaves out only the performance binary: the collection sets up Chromium, the grammars and Soufflé's WebAssembly module as Hosts does, builds registry dependencies without instrumentation, and records the coverage of the `mara` that the CLI tests start. PRs restore the tool, coverage database and Nx context together. An older baseline includes intervening changes. Missing or incompatible coverage runs the selected projects' full suites for that profile.

After each merge to `main` that changes more than `.zban/` the same workflow refreshes the baseline, so that a PR compares against a recent `main`. The refresh starts from the newest baseline, the tool and the builds of the dependencies, each from a cache, and lets nx-rust choose between re-collecting the affected tests and collecting every test. A newer merge cancels the refresh of an older one, and a refresh, like the rerun of any run on `main`, publishes only while `main` holds the same code, `.zban/` aside, so merges in quick succession leave the baseline further behind until one refresh completes. A refresh in which no test yields new coverage publishes nothing either, and it fails unless every test it ran passed. A PR whose base has no baseline takes the newest one, and the changes since only widen its selection. A refresh that re-collects only the affected tests does not move the other tests to the new commit, so a merged file that coverage cannot follow, such as a manifest, would keep PRs on the whole suite of its crate. nx-rust collects every test in that case and names the files. A change of comment lines alone in the root `Cargo.toml` does not count.

Coverage misses two kinds of work, and a [rule](../Cargo.toml) in `[[workspace.metadata.affected.rule]]` selects the tests of each by path. Code that runs inside Node or a browser reports none, so a change to what those hosts are built from selects the host tests. A `mara` that a signal ends writes none, so a change to the code of `mara` selects the tests that end one so. Name a new test of that kind so that the rule's filter matches it. List a new test of either kind in [the selection check](../scripts/check-coverage-selection.sh). Coverage also misses a file that `include_str!` embeds, so another rule selects the `facts` suite for a change to its program.

Before a collection of every test publishes a baseline, that check edits one engine function in a private clone and runs the affected tests. The executed cases must equal the cases that cargo-affected selects and include each listed test. The check also runs one crate with an incompatible baseline and without one, and expects its full suite. A failure leaves the previous baseline in use. The check cannot find an unlisted test. It refuses a baseline that was not collected at `HEAD`, because the commits since also select tests and can hide a wrong rule. So a refresh that collects every test, by nx-rust's choice or after a lost baseline, runs the check too, and one that re-collects only the affected tests publishes without it.

Put tests that call the library directly in modules under `crates/mara-in-process/tests/library/`. An edit to a test binary's root selects the whole binary.

The Hosts jobs and the nightly coverage share the [host prerequisites](../.github/actions/host-prerequisites/action.yml). They restore the pinned grammars from a cache entry keyed by the pins in `.mara/config.toml` and the built-in catalog, so a normal run downloads none. After a change to either file, a [script](../.github/scripts/add-grammars.sh) downloads them, tries a failed download again after 5, 20 and 60 s, and then fails the job with Mara's error. A run that restored the grammars skips the script, which would build `mara` only to confirm them: Mara checks a grammar against its pin each time it loads one, so a damaged copy fails `mara project validate` in the Hosts jobs.

A full run keeps on Hosts only the CLI integration binary that needs the builds of the hosts and Chromium. Every other test runs in the Native jobs, except the performance tests that Release runs from its optimized build. The Native jobs have only native Soufflé and the Rust workspace, and a new test binary joins them. If it needs more, add it to the `ci-functional` filter in [nextest.toml](../.config/nextest.toml) and to the nextest command of the Hosts jobs, which builds only the binaries it names. Each Hosts job builds the hosts and native Soufflé before its tests, which install both, so a run passes when the cache holds no Soufflé.

A full run executes each test of the performance binary in one build. Release runs the tests of the optimized build, and the Native jobs run the modules `warm` and `warm_code`, which only a debug build has. After its tests, each of these jobs lists them again with the same arguments and [reports](../.github/scripts/performance-tests.mjs) which tests of the binary its build has and which it runs. The required check compares the reports and names each test that runs in no job or in more than one:

- If a new test exists only in debug builds, put it in one of the two modules or add its module to the filter of the step "Native tests" in [checks.yml](../.github/workflows/checks.yml).
- If a test should run in no build, mark it `#[ignore]` for every build. The check also accepts a test ending in `_growth_per_doubling` that the Release job leaves out, because the nightly run measures it.

Every job also reports the scope that suite selection gave it. The check fails when one is missing or they differ, and compares the tests only on a full run. On any other run, Hosts runs the debug performance binary whole whenever that run needs it.

To shorten a full run, add a shard of the kind whose jobs are the slowest, on both architectures:

1. Add a Hosts or Native job to each architecture in [ci.yml](../.github/workflows/ci.yml), with the next `shard`, and raise `shards` in every job of that kind.
2. Name it in the `needs` of that architecture's required check and add one `success` to the results that the check expects.
3. Raise the count of that kind and the number of jobs in the [test](../packages/mara-npm/tests/ci-jobs.test.ts), which names whatever is missing.

The last Hosts job runs the npm tests and the first the project validation, whatever their number. Each shard is a job of its own name and not one of a matrix, because [a matrix can report success](https://github.com/orgs/community/discussions/211624) for a job that no runner took. A run starts 14 jobs, so four runs fit the 60 concurrent jobs of the organization's Team plan. The jobs of a fifth wait.

The name of a host test decides its job, because the Hosts jobs share the sorted list by position. A new test moves every test after it to the other job, and a rename moves those between its old place and its new one. Compare both jobs with `cargo nextest list --workspace --profile ci-functional --test hosts --partition count:1/2`, then `count:2/2`. Give the heavier share to the first job: the npm tests keep the cores of the last one busy. If one test takes longer than the rest of its job, move some of its cases to a Vitest module and a test of their own. Every such module starts Vitest again, and a browser module Chromium too, which costs 1 to 2 s of processor time.

`library_timing` allows the event loop of its Node process a wait of at most 200 ms. nextest gives it every test slot, but does not hold back the npm tests beside it. It runs last in the first Hosts job, away from them. If a new host test moves it to the last job and it fails there, run the npm tests before the host tests.

At 02:23 UTC each night, [Nightly performance](../.github/workflows/performance.yml) checks CPU growth and 64× work counts on both architectures on `main`. To start the same advisory checks manually, run `gh workflow run performance.yml --ref main`. The jobs skip other refs. Each job summary shows failing operations and measured growth for scaling regressions. It links to changes since the last scheduled run that passed on both architectures.

On a full run, each Hosts job starts the optimized WebAssembly build of the browser package before it installs the host prerequisites. Release starts the optimized build of the performance tests before lint, whenever it runs those tests. Each build runs in the background, in a build directory that the steps beside it do not use. The later command runs the same build under the same condition, so it waits for the build, finds it done and reports any error itself. A [test](../packages/mara-npm/tests/ci-early-builds.test.ts) keeps each pair alike. Start no build that a later command does not wait for: it could still run while a step saves Cargo's build directories.

Debug builds optimize registry dependencies at level 1, as the [workspace manifest](../Cargo.toml) sets, because the tests compile grammars with them. The keys of the Cargo caches do not cover the profile, so raise their version when it changes. The Native jobs restore the debug builds that the first Hosts job saves. Both build the same registry dependencies.

Each job that sets up the toolchains first restores the pinned Rust toolchain from a cache entry keyed by the runner image, the architecture and `rust-toolchain.toml`. `rustup toolchain install` then finds it installed and downloads nothing. A restore that did not complete counts as a miss, so the job removes what it left and installs the toolchain anew. When the entry is missing, the Release job of that architecture saves it after setup, on any run that does more than validate. A run that only validates restores the entry and never saves it. The steps are in [checks.yml](../.github/workflows/checks.yml) and not in the shared setup action, because the release workflow uses that action and restores no cache.

The setup action and the restores of the Rust toolchain, Cargo's build directories, Soufflé and the coverage baseline need nothing from each other, so each job starts them as [background steps](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepsbackground), and one `wait-all` step waits for all of them. Only then can a step read their outputs or use the tools. The toolchain is still being restored while the setup action runs, so CI passes `rust: "false"` to it and installs the toolchain after the wait. The release passes no input, so the action installs it there. A [test](../packages/mara-npm/tests/ci-jobs.test.ts) fails when a restore or the setup action does not run in the background, when a background step stands below the wait and when a step above it reads an output of one. A new restore needs no change of the test. actionlint 1.7.12 does not know `background` and `wait-all` and reports each of them as a syntax error.

The setup action takes pnpm from its npm package for the runner's architecture and checks it against a pinned SHA-256. After a change of `packageManager` in `package.json`, put that version and the SHA-256 of both `@pnpm/exe.linux-x64` and `@pnpm/exe.linux-arm64` of it in the [action](../.github/actions/setup/action.yml). While the two versions differ, a test fails, and every job fails in the setup with a message that names the file and the values.

Use full Git history with the `v0.3.0` tag, the pinned Rust toolchain, Node 26.1.0 or later, the repository's pnpm, cargo-nextest 0.9.152 and cargo-hakari 0.9.39, which every Nx run of a cached Rust task needs. Install it with `cargo install cargo-hakari --version 0.9.39 --locked`. Install dependencies with `pnpm install --frozen-lockfile` and the pinned Chromium with `pnpm exec playwright install chromium`. Build both Soufflé targets and cache the pinned grammars with `mara code add rust` and `mara code add typescript` before validation.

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

`pnpm run test:affected`, which is `nx affected -t test` with `NX_RUST_TEST_MODE=affected`, runs the tests that coverage and the two rules select for the change of a worktree, against the baseline in its `target/affected`. Without a baseline it runs the whole suites of the affected projects. It needs cargo-affected at the commit that the nightly pins, and never stands for the full suites before submission.

- After cloning, run `scripts/refresh-coverage-baseline.sh` once. It collects the baseline in the main checkout under the default profile: the target `coverage-artifacts` first links Soufflé and the Node addon beside the instrumented `mara` in `target/affected/build`. A worktree never collects.
- A new worktree runs `scripts/copy-coverage-baseline.sh` in its setup, after installing the dependencies and copying Soufflé. [t3.json](../t3.json) defines that setup as the script `Set up a worktree`. T3 Code runs it only after it is imported once in the project's settings on each machine. It offers no import for a script whose name or command a saved one already has, so after a change here, edit the saved script or delete it and import again. The script copies the database and nx-rust's record of its context from the main checkout, or nothing when that has none. A baseline of an older commit stays valid: the changes since count as changes of the worktree, so selection only widens.
- After a pull request merges, the agent that followed it runs `scripts/refresh-coverage-baseline.sh` again. An agent that begins an issue runs it too, because each machine has its own main checkout and the merge may have come from another one. It refreshes when the last refresh is 10 or more commits behind `main`, not counting those that change only `.zban/`, or when a commit since changed `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`, and only if the main checkout is on a clean `main`, which it fast-forwards. Refreshes of one checkout run one after the other, and each records the commit at which it started, because `main` can move during a collection.
- A refresh re-collects the tests that the commits since the last one affect, with 8 test threads and through Berth where installed, so that other work on the machine goes on. It took 30 s after a one-line edit, and the first collection of every test 4 minutes, against 90 s with all threads. After commits that change no Rust code only the six tests whose `mara` is stopped on purpose run, they yield no coverage, and cargo-affected ends with an error. nx-rust then keeps the baseline and its record, and the script accepts that failure by the two messages that name it if every test that ran passed. After another failure it collects every test if the record is gone, and otherwise fails without counting the refresh as done. `--force` collects every test in any case.
- Read `target/affected/coverage.db` only through cargo-affected. Another reader can leave a `-wal` file beside it, and nx-rust then runs the full suites.
- nx-rust uses a baseline only in the context of its collection, which holds `TMPDIR`, the versions of Node, nextest and the compiler, the Soufflé binary and the collector. Collect and test with the same `TMPDIR`. After an upgrade of one of the tools that changes none of the files above, run the script with `--force`, because it cannot see that the baseline no longer fits.

### Combine the local test reports

`pnpm run test:evidence` runs the suites of `pnpm run test`, gives their reports to Mara for one candidate and prints what they prove. It writes the rows of [`test-results`, `test-execution` and `unmatched-cases`](results.mara.md#read-the-states) to `target/evidence/`. For partial evidence, name the Nx projects to run, as in `pnpm run test:evidence mara-npm`.

`pnpm run test` writes these reports:

| Suite | Report |
| --- | --- |
| Each crate | `target/nx-rust/junit/<crate>.xml` |
| `mara-npm` | `target/vitest/mara-npm.json` |

- The candidate is the commit. With uncommitted changes, it is the commit and the Git tree of the files, as `<commit>+tree.<tree>`.
- Another test run in the same checkout can replace the report of a crate. `test:evidence` then stops without evidence. Run it again.
- The run fails when a suite fails, a linked test has the state `fail`, `error`, `flaky`, `ambiguous`, `stale` or `not_a_test`, or a case fits no test. It lists linked tests that are `not_run` or `skipped` and counts those that are `unavailable`, without failing.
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
- Take only reports of this run. Give Vitest a file in a new directory, which no other run writes or removes. The path of a crate's report is fixed, so require that the output of the run names the run ID in the report.
- Run every suite without the Nx cache. When the same inputs ran twice, Nx can restore the report of one run with the output of the other, and the run IDs then differ.
- **Rejected** Combining the reports of an earlier `pnpm run test`. No report names the source that it tested, so an old one would count for the new candidate.
- **Rejected** Comparing the times of reports and files. A checkout changes the times of files, and a report that another run wrote is as recent.

---

### Merge without the latest `main`

The `Protect main` ruleset requires both architecture checks and a squash merge. It does not require an up-to-date branch. A pull request with squash auto-merge merges when its checks pass and it has no conflict, even if `main` moved after the checks started.

Two pull requests can pass separately and still break `main` together. For example, one deletes a Mara item while the other adds a link to it. The full CI run on `main` detects the failure after the merge. The agent that followed the pull request [fixes or reverts the cause](../AGENTS.md#git--hand-in). A [release](#release-workflow) needs a passing full run of the code that it publishes.

## Release workflow

Set the workspace version in `Cargo.toml` and update `Cargo.lock` in one commit. `main` may carry the next version before its release, so that a development build reports a version no published package has. Until that release, Prepare accepts a live dispatch on `main`, and only the approval of the `release` environment stops it from publishing. Use a clean checkout of that commit, including `docs/`. Pack only tracked regular docs with UTF-8 names and no line breaks. Extra files, even ignored files, or modified content fail the package check.

```sh
pnpm nx run mara-npm:pack-dispatcher
pnpm nx run mara-npm:pack-native:release
pnpm nx run mara-npm:verify-install
```

Use the default `target/` for the browser build. Leave `CARGO_BUILD_TARGET` and Cargo's `build.target` unset for native builds. The verifier installs the tarballs in `dist/npm` and runs with Chromium and no compiler on the runtime path. For a published version, use `--registry=<version>` at that commit. Both write the [Vitest report](results.mara.md#match-vitest-cases-to-linked-tests) to `dist/verify-install.json`.

Before publication, [measure wall time on omahawk](performance.mara.md#measure-wall-time-on-omahawk) at the exact `main` commit you plan to release, or before the merge at a commit that differs from it only in `.zban/`. Record the commit SHA and the results in the zban issue for that release.

1. Dispatch `.github/workflows/release.yml` with `dry_run` enabled and `dist_tag` set to `next` by default. The version comes from Cargo. Use a SemVer version and a tag matching `^[a-z][a-z0-9._-]*$`. A prerelease cannot use `latest`. Existing versions or Git tags stop preparation.
2. The dispatcher build and both Linux builds start together. On each platform, Verify install runs the installation checks on the two finished packages and records their checksums, and Dry run waits for it. Verify both Linux builds, package contents, SHA-256 checksums, installation, the npm dry run, the proposed notes, and the grammar catalog check. That check downloads every built-in grammar from its real repository, compares it with its pins, and resolves a sample marker. The workflow does not run CI. Before publication, require passing CI on the same `main` commit. If that commit changes only `.zban/`, also require the passing full run of the last commit that changes anything else, which `git log -1 --format=%H -- . ':!.zban'` prints.
3. Only a live dispatch on `main` publishes. When a dry run on `main` passed on the same commit and GitHub still has its packages, the live run publishes those packages and skips the builds. Otherwise it is a full run: it passes step 2 on its own commit before it publishes. Prepare prints which of the two it is, with the link of the dry run. A failed lookup stops the run. Publication uses npm Trusted Publishing with provenance, records existing dist-tags, publishes native packages first, checks their SHA-1 hashes in the registry, then publishes the dispatcher.
4. Registry checks on both platforms run `npx --yes --ignore-scripts @convesoft/mara@<version> --version`, verify installation, and check that only the requested dist-tag moved. After they pass, the workflow creates the annotated `v<version>` tag on the recorded commit, publishes GitHub release notes, and attaches tarballs and `SHA256SUMS`.

For a partial publication, rerun failed jobs in the same run with the original artifacts. The rerun keeps the chosen dry run, so do not rerun jobs of that dry run until the release is complete. Once new artifacts replace the recorded ones, the live run fails, and a partial publication can no longer continue. Existing npm versions must match by SHA-1, the tag by commit, and uploaded assets by SHA-256. A mismatch fails the run. The job preserves existing release notes and retries incomplete uploads.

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
