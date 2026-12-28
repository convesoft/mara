# Performance

## Measure work and scaling

Run `mara --debug-stats project validate` to see the work behind validation. Compare `file_reads`, `parses`, and `program_runs` on a first run and a repeat in the same [daemon session](daemon.mara.md#sessions-watching-and-concurrency).

- A file read is one read of a file's contents by the host. A stat or a failed read is none, and a browser workspace reads no files: the contents that the caller supplies or writes are hashed by the engine and are no file reads.
- `hashes` counts file contents hashed during input checks. Each declared program file counts once on a cold request, zero on a settled warm request, and once per [required reread](engine.mara.md#project-inputs) after an edit.
- Requests share program contents with the inventory. Validation and evaluation keys reuse the tracked hashes of program files and their includes. Combining hashes adds no file hashes.
- A built-in check step is one item or edge that a built-in check visits.
- A request that the daemon serves reports the daemon's counts for its project's session: the work done since the session's previous response, the opening of the session and background re-derivation after a watched change included. The client adds none, and starting a daemon is not counted.
- `--debug-stats` makes the stats line the last line on stderr, after any diagnostic: also when the request fails or its arguments are rejected. Stdout stays the operation's.
- The stats line is a JSON object of exactly `format_version` (1) and `file_reads`, `hashes`, `parses`, `snapshot_builds`, `code_scans`, `subprocess_spawns`, `check_steps` and `program_runs`. Key order carries no meaning.
- The Node client's and the browser workspace's debug stats option reports, beside each call's result and never inside it, the object that the call's stats line would hold.

Use the seeded engineering corpus in `crates/mara/tests/performance`. Each cluster contributes 25 items. The 1× case has eight clusters. Larger cases add clusters at bounded depth. At 64×, check work counts and report post-edit latency for diagnosis.

- Check counters in disposable projects. Reset writes to identical inputs for every run. Include cold and warm reads, shared targets, and code scans. Conversion uses a fixed 0.3.0 input.
- Run `dev performance` (`cargo nextest run --locked --release --package mara --test performance`) alone for release CPU measurements. Compare adjacent sizes against [REQ-NEAR-LINEAR-SCALING](#01M7BF6H3K1M4HMG6CW2B85VQK). Never use a cached timing.
- Leave `NEXTEST_PROFILE` unset for the local checks. For the performance binary, the [release job](distribution.mara.md#continuous-integration) leaves out only tests ending in `_growth_per_doubling`. The nightly job runs that set with the same samples and limits, then runs the ignored `_64x` tests.

### Keep a local run on one CPU class

On Linux, cores of different classes can take different amounts of CPU time for the same work. Choose one class before measuring. Report the result even if the check fails ([ADR-SCALING-CPU-TIME](decisions.mara.md#01M7DTPFQMCA1VN75741RKEDR6)).

Check which CPUs your shell can use and which share a capacity.

```sh
taskset -pc $$
grep . /sys/devices/system/cpu/cpu[0-9]*/cpu_capacity
```

Set `cpus` to allowed CPU IDs with the same capacity. If Linux omits capacities, check the core models with `lscpu -e=CPU,MODELNAME`. If you cannot distinguish classes, use the ordinary command above.

```sh
cpus=4-7  # Example only. Use your own list.
berth --exclusive taskset -c "$cpus" cargo nextest run --locked --release --package mara --test performance
```

While the tests run, use `pgrep -af '[/]performance-.*growth_per_doubling'` in another terminal. Run `taskset -apc PID` with a test PID from the output. Each thread should list only the CPUs you chose.

### Verify the reference machine

Before a reference run, check the [host and CPU placement](#01M9V2XVATJDT64VQ511PBGQA6). Other local runs and CI keep their usual settings.

```sh
hostname
uname -s
lscpu
taskset -pc $$
lscpu -e=CPU,CORE,CACHE
grep . /sys/devices/system/cpu/cpu[0-7]/cache/index3/size
```

Stop if the host or topology differs or the shell cannot use all of CPUs 0-7. Check that they occupy eight distinct cores and share the 96 MiB L3 cache (`98304K`). CPUs 16-23 are their respective SMT siblings.

Run each benchmark with `berth --exclusive taskset -c 0-7`. After preparing the [test dependencies](distribution.mara.md#continuous-integration), run the 64× work counters and the full checks in turn.

```sh
berth --exclusive taskset -c 0-7 cargo test --release --package mara --test performance -- --ignored 64x
taskset -c 0-7 dev checks --variant performance
```

[Check the scaling test threads](#keep-a-local-run-on-one-cpu-class) for affinity `0-7`. Neither the work counts nor the scaling ratios measure the [absolute time budgets](#01M7BF6H47MJ8H16R3B4S7750T).

### Measure wall time on omahawk

[Verify the reference machine](#verify-the-reference-machine) first. Put Hyperfine 2.0.0 on `PATH` for this run only.

```sh
berth --exclusive taskset -c 0-7 cargo test --release --package mara --test performance -- --ignored reference_budgets --nocapture
```

In each of five rounds, time the release CLI from launch through exit without a shell. Use `get` of the first item with JSON output and work counts. Leave the filesystem cache intact.

1. At 16×, time a cold read, a settled daemon read and a cold `project validate`. Cold calls bypass the daemon.
2. At 16× and 64×, change the first item's title and immediately time the daemon read. Check the new title.
3. During validation of the edited 16× project, time another daemon read. Verify that the daemon's Soufflé process spans the read.

Record each sample, the median, the range and any failures. Fail on any incorrect response or any 16× sample over its [limit](#01M7BF6H47MJ8H16R3B4S7750T), including the first read after an edit.

### Compare executables

To compare the Rust version with a port, or a change with an older build, time both on the same projects. Put [Hyperfine](https://github.com/sharkdp/hyperfine) 2 on `PATH`.

```sh
mise x hyperfine@2.0.0 -- dev benchmark cli port=/path/to/mara
mise x hyperfine@2.0.0 -- dev benchmark cli port=/path/to/mara -- --only get --size 200
```

- `mara` is the release build of this checkout. Name any number of other executables. Each needs an optimized build, with its `souffle` where it looks for it, as in [Check a port](distribution.mara.md#check-a-port).
- It generates lean projects of 200 and 3,200 items, the item counts of 1× and 16×, with Rust code at grammar level. Each executable has a home and a daemon of its own.
- Before any timing, each executable must give the answers and write the file that `mara` does. The run stops at the first difference. It also stops when a timed run fails, and when a timed MCP session gives another answer. `--only <case>` leaves out what an unfinished port lacks.
- The cases are `version`, `get`, `get-warm`, `get-after-edit`, `mcp`, `search`, `list`, `code`, `validate`, `grounding` and `update`. `get-warm` reads from a running daemon, and `get-after-edit` does so right after another program saved the item's document. `mcp` is a whole session of `mara mcp` with a running daemon, as an agent uses it: the handshake and 20 reads, each sent after the answer to the one before it. Hyperfine cannot time that, so the script does, without the CPU time. These three report the daemon's peak memory. The others run without a daemon.
- It prints the median, the range, the CPU time and the peak memory of each case, and the time against `mara`. The order of the executables rotates. Each case starts once the project has been unchanged for 2 s, because until then a daemon [reads its files again](engine.mara.md#project-inputs) for each request.
- On 2026-12-28, two builds of 0.4.1-rc.5 differed by up to 8% in the cases of about 1 ms and by up to 6% in the others at 3,200 items. Do not read more into a smaller difference.

### Compare addons and browser modules

The Node addon and the browser module are each one file with a fixed interface ([Hosts](hosts.mara.md)), so another build can take its place.

```sh
dev benchmark addon port=/path/to/mara.node
dev benchmark browser port=/path/to/mara.wasm -- --only validate --size 200
```

- `mara` is the release build of this checkout. The projects, the check of the answers before any timing, `--only` and `--size` are those of [`dev benchmark cli`](#compare-executables). Neither command needs Hyperfine.
- `dev benchmark addon` loads the file in Node processes and calls its one function. The file needs `mara` and `souffle` beside it, as in the [native package](distribution.mara.md#packages). `get-warm` and `get-after-edit` go through a running daemon. The other cases run in the Node process, whose peak memory it prints, Node's own included.
- `dev benchmark browser` puts the module into the browser package of this checkout, with its workers and its Soufflé, and calls `workspace.run` in Playwright's Chromium. It prints no memory, because the module's memory belongs to a worker that gives it to nobody. A workspace keeps what it derived, so an untimed edit precedes each run of `validate` and `grounding`. The [browser loads no grammar](hosts.mara.md#browser-workspace), so its times do not compare with those of the addon.
- `load` is the time from loading the file in a new process or page to its first answer. The start of Node or Chromium does not count. The other cases time single calls, after three untimed ones. Every timed call must also give the answer of `mara`.
- On 2026-12-28, this checkout and the published 0.4.1-rc.5, which has the same code, differed by up to 5% as a browser module. As an addon they differed by up to 12% in the daemon cases, which take less than 5 ms, and by up to 8% in the others.

## Profiling

- Profile a release build with line tables: `[profile.profiling]` inheriting `release`, with `debug = "line-tables-only"`.
- `samply` gives CPU profiles, `perf` with `inferno` flamegraphs, `valgrind --tool=callgrind` exact instruction counts, `heaptrack` allocations.
- Unprivileged profiling needs `kernel.perf_event_paranoid` ≤ 1. `samply` on many-core machines needs `kernel.perf_event_mlock_kb` ≥ 2048.

## Requirements

---

<a id="01M7BF6H3A6YQ43351V9YSV3SQ"></a>

### Work follows what changed

| Type | Requirement |
| --- | --- |
| ID | REQ-WORK-FOLLOWS-CHANGE |
| Status | Accepted |
| Contributes to | [GOAL-FAST-AT-SCALE](product.mara.md#01M7BF6H5JHS6GZ8CMB98MBTMM) |

A request performs derivation work only for inputs it reads; undeclared files and `.git` cause none. A host that keeps state between requests also limits that work to inputs that changed since the previous request: unchanged inputs, failed requests and idle time cause none. When planning link text edits, `item rename` validates UTF-8 at most once per affected document.

---

<a id="01M7BF6H3K1M4HMG6CW2B85VQK"></a>

### Cost grows near-linearly with corpus size

| Type | Requirement |
| --- | --- |
| ID | REQ-NEAR-LINEAR-SCALING |
| Status | Accepted |
| Contributes to | [GOAL-FAST-AT-SCALE](product.mara.md#01M7BF6H5JHS6GZ8CMB98MBTMM) |

On the generated corpus ([Measure work and scaling](#measure-work-and-scaling)), each operation's time except that of `project convert` grows at most 2.3× per doubling from 1× to 16× ([ADR-NO-CONVERTER-SCALING](decisions.mara.md#01M7F9N0JK7BSWE98V9VTCGBV0)). Built-in checks do work linear in items plus edges, and validation runs each program once.

---

<a id="01M7BF6H3T3589901T1AE0ADHM"></a>

### Reads do not wait for validation

| Type | Requirement |
| --- | --- |
| ID | REQ-READS-DURING-VALIDATION |
| Status | Accepted |
| Contributes to | [GOAL-FAST-AT-SCALE](product.mara.md#01M7BF6H5JHS6GZ8CMB98MBTMM) |

A read issued during a long validation of the same project completes within its warm budget ([REQ-TIME-BUDGETS](#01M7BF6H47MJ8H16R3B4S7750T)).

---

<a id="01M7BF6H47MJ8H16R3B4S7750T"></a>

### Time budgets at 16×

| Type | Requirement |
| --- | --- |
| ID | REQ-TIME-BUDGETS |
| Status | Accepted |
| Contributes to | [GOAL-FAST-AT-SCALE](product.mara.md#01M7BF6H5JHS6GZ8CMB98MBTMM) |

On the [reference host](#01M9V2XVATJDT64VQ511PBGQA6) at 16×, each cold CLI read takes at most 200 ms and each warm daemon read takes at most 20 ms. A cold `project validate` takes at most 1 s. Apply each limit to every sample in the [reference run](#measure-wall-time-on-omahawk).

---

## Decisions

---

<a id="01M9V2XVATJDT64VQ511PBGQA6"></a>

### Pin reference runs to eight cores on omahawk

| Type | Decision |
| --- | --- |
| ID | ADR-REFERENCE-MACHINE |
| Status | Accepted |
| Justifies | [REQ-TIME-BUDGETS](#01M7BF6H47MJ8H16R3B4S7750T) |

Use CPUs 0-7 on the Linux host `omahawk` (AMD Ryzen 9 9950X3D) for [reference measurements](#verify-the-reference-machine). Unrestricted placement can spread work across L3 caches of different sizes or put two threads on the same core. This placement applies only to reference runs.

---

<a id="01MAYEM1YXZJQ4XTP3W04V26GQ"></a>

### Benchmark whole processes of any executable

| Type | Decision |
| --- | --- |
| ID | ADR-BENCHMARK-CLI |
| Status | Accepted |
| Contributes to | [GOAL-FAST-AT-SCALE](product.mara.md#01M7BF6H5JHS6GZ8CMB98MBTMM) |

- **Decision** Time each command from launch to exit with Hyperfine, on generated projects of fixed content. Any executable with the same command line can take part, so a port to another language runs the same benchmark.
- **Decision** Time the Node addon and the browser module the same way, through the interface that their users call, because a port replaces those files too.
- **Decision** Check the answers and the written files of every executable before timing it, because a wrong answer can be fast.
- **Decision** Report times without a limit, because they depend on the machine. The [reference run](#measure-wall-time-on-omahawk) holds the limits.
- **Rejected** The `performance` suite with `MARA_BIN`. It proves work counts and scaling of one executable and needs the counters of `--debug-stats`, which a port can lack at first.
- **Rejected** Benchmarks of library functions. They run inside one process and cannot run a port.
