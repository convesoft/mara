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
- Run `pnpm nx run mara:test:performance --skip-nx-cache` alone for release CPU measurements. Compare adjacent sizes against [REQ-NEAR-LINEAR-SCALING](#01M7BF6H3K1M4HMG6CW2B85VQK). Never use a cached timing.
- Leave `NEXTEST_PROFILE` unset for the full local checks. For the performance binary, the [release job](distribution.mara.md#continuous-integration) leaves out only tests ending in `_growth_per_doubling`. The nightly job runs that set with the same samples and limits, then runs the ignored `_64x` tests.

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
NX_DAEMON=false NX_USE_LOCAL=true berth --exclusive taskset -c "$cpus" pnpm nx run mara:test:performance --skip-nx-cache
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
NX_DAEMON=false NX_USE_LOCAL=true berth --exclusive taskset -c 0-7 pnpm run checks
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
