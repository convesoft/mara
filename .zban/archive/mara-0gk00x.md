---
title: Purge redundant tests and repeated test workloads
status: done
type: task
created_at: 2026-12-15T06:26:55Z
closed_at: 2026-12-15T11:33:26Z
---

Remove duplicate and brittle tests while retaining distinct behavior and documented checks, including REQ-WORK-FOLLOWS-CHANGE, REQ-NEAR-LINEAR-SCALING and REQ-SAME-RESULT-ON-EVERY-HOST.

- [x] Audit duplicate coverage and remove low-signal tests.
- [x] Compare test work and verify the remaining suite and enforcement map.

The uncached six-project test run took 43.6 s after the purge and 91 s before it. The active top-level test count fell from 1,001 to 938. `pnpm run checks` passed, including 32 release tests. The enforcement map has no missing or unavailable checks.

## Decisions made

- Keep distinct failure modes and remove repeated executions even when this leaves more than half of the named tests.
- Check exact cold work at 1×, 4× and 16× in independent projects concurrently. Keep the 64× sweep in the nightly run.
- Share the direct CLI result across hosts and compare each host's response and files independently.

## CI timing

Target a tenfold reduction in elapsed CI time on both Linux jobs. Keep the checks required by ADR-CI-CHECKS and ADR-COUNTERS-GATE-PULL-REQUESTS.

- [x] Profile CI and reduce the longest steps.
- [x] Check the full workload and record how far the change gets.

## Summary of Changes

[CI run 49482451276](https://github.com/convesoft/mara/actions/runs/49482451276) took 732 s on x64 and 620 s on ARM after the purge. The 10× targets are 73 s and 62 s. Setup alone took about 120 s on both runners with cache hits.

On four local cores, `berth --exclusive taskset -c 0-3 env CI=true pnpm nx run-many -t test --skip-nx-cache --output-style=static` took 208 s with the default profile and 92 s with `NEXTEST_PROFILE=ci` (one run each, 938 active tests). An intermediate profile that gave every wait equal priority took 112 s.

Five alternating pairs of eight timestamp tests after warm-up gave medians of 6.375 s (6.367–6.381) and 3.461 s (3.448–3.466). Five alternating pairs of the release CLI, MCP, hub and search workload gave 38.080 s (37.802–51.415) and 20.105 s (19.966–32.975). Each pair ran the same operations on four cores.

`berth --exclusive pnpm run checks` with the CI settings passed in 207 s locally. The 34 release checks took 86.9 s, including 72.8 s for warm daemon scaling. The local measurements do not demonstrate a tenfold CI improvement. All 120 enforcement entries have the expected status.

## Decisions made

- Start long waits early and reserve all slots for the final Node timer (ADR-NODE-VALIDATION-TIMING).
- Give CLI and MCP separate generated projects. Keep every operation, size, sampling rule and growth limit (REQ-NEAR-LINEAR-SCALING, ADR-SCALING-CPU-TIME).
- Keep both Linux architectures and uncached release tests (ADR-CI-CHECKS, ADR-NX-RUST-TASKS). Overlap Chromium and grammar installation, use runner libraries and omit debug symbols and incremental state on CI.

## CI follow-up

- [x] Reproduce the x64 daemon shutdown failure in [job 152346630052](https://github.com/convesoft/mara/actions/runs/49487775584/job/152346630052). Check daemon exit independently of client scheduling and retain the cleanup assertions.

Pausing each query client before stopping the daemon reproduced all four shutdown failures. Only the client PID remained each time. Exclude that PID alone from the immediate check, then require the client's original exit status and diagnostic. All four passed with the client paused, then passed ten iterations without the pause. The full local checks passed, including 618 main tests and 34 release checks.

- [x] Fix the stale socket and browser recovery races in [ARM job 152353225283](https://github.com/convesoft/mara/actions/runs/49489748701/job/152353225283) without losing REQ-FIRST-CALL-IN-PROCESS or REQ-EVALUATION-TIME-LIMIT coverage.

The daemon tests now wait for the leftover socket to refuse connections before testing the next read or start. Both passed five repetitions each on x64. The ARM socket race did not reproduce locally.

A 1.2 s delay on the successful module download reproduced the browser failure. Keep the 1 s deadline for the stalled evaluation and module load. Restore the default deadline for the successful evaluation after each failure. The delayed recovery passed, as did all local checks, including 618 main tests and 34 release checks.

## Advisory performance measurements

- [x] Keep correctness, release checks and deterministic work counters required on both architectures. Move statistical growth and 64× stress runs to nightly reports with operation, growth and last good commit range.
- [x] Align ADR-COUNTERS-GATE-PULL-REQUESTS, ADR-CI-CHECKS and ADR-NX-RUST-TASKS with the maintainer's direction. Verify both profiles and full local checks.

## Decisions made

- Keep 23 release checks required on both architectures. Run the other 11 tests with the original sampling and thresholds both locally and nightly. Run the two ignored 64× cases nightly. A failed scheduled run reports the operation, measured growth and changes since both architectures last passed.
- The release lists matched exactly. Full local checks passed with the default and CI profiles. All 11 scaling tests and both 64× cases passed separately. Actionlint, project validation and all 120 enforcement entries passed. Exercised the report with a sample regression, missing baseline and failed lookup.

## Parallel checks

- [x] Balance two functional test shards from CI timings and run release checks in parallel on each Linux architecture. Preserve the required checks (ADR-CI-CHECKS and ADR-COUNTERS-GATE-PULL-REQUESTS).
- [x] Evaluate affected test selection for libraries and verify full functional coverage (ADR-NX-RUST-TASKS).
- [x] Measure the GitHub run against a2c73df and account for runner time.

## Decisions made

- Use the times from [the last unsharded CI run](https://github.com/convesoft/mara/actions/runs/49498463484) and each test's share of the nextest slots to group complete binaries. Put the long native waits on the runner without browser setup. The two pass logs on four local cores contain exactly the 618 original Mara tests, 325 on hosts and 293 on native. The release command ran all 23 required tests.
- Run full library tests. On this branch Nx selected all six test projects and for an engine edit it selected five. The four supporting crates took 5.2 s together on x64. The plugin needs a coverage baseline to narrow tests within a crate and still runs integration tests of a changed binary.

[CI on 51ba5dc](https://github.com/convesoft/mara/actions/runs/49503187452) took 195.2 s from the first job log through the final required check, down from 380.6 s on a2c73df. Summed job durations rose from 711.2 s to 945.9 s. Both runs restored the Cargo caches. These are single observations and exclude any queue before the first runner started.

On each architecture the 325 and 293 passing Mara tests matched all 618 baseline names exactly once. The 210 other Rust tests and 23 release checks matched by name too. Both npm runs passed all 110 tests. Full local checks, workflow lint, schema and project validation passed. The enforcement map had no missing or unavailable checks.

## Affected tests on pull requests

- [x] Select affected projects and individual Rust tests on PRs. Keep full main and local checks and both release gates (ADR-CI-CHECKS, ADR-NX-RUST-TASKS, ADR-COUNTERS-GATE-PULL-REQUESTS).
- [x] Collect coverage nightly on each architecture. Verify fallback and measure selection on representative changes.

## Decisions made

- Use two levels of selection. In a disposable checkout, the nightly profile recorded 284 tests. Editing the hexadecimal length check picked five of six projects, 18 tests in that profile and all CLI integrations. Removing the selector restored all 284 tests. A package test edit selected two projects and ran 110 npm, 74 Mara and 10 host tests. A docs edit ran project validation. Both architectures always run release correctness and deterministic work counts.
- Keep CI configuration and workspace changes on the full path. The full local checks passed with 938 regular and 34 release tests. Actionlint, zban and project validation passed. All 120 enforcement entries had proof or needed none.

The [hosted trial](https://github.com/convesoft/mara/actions/runs/49509412652) collected 284 tests on each architecture. The engine sample restored that coverage, selected 18 of 284 Rust tests and passed all 251 integrations on the hosts shard. The package sample ran both selected projects and all 10 host integrations.

Hosts job seconds on x64 and ARM respectively, one warm-cache run each, were 203.4 and 176.8 for full, 66.5 and 70.0 for docs, 180.1 and 174.9 for packaging, 194.3 and 179.9 for the engine. These are job times. The independent release checks took 126.7 and 82.2 seconds. Rust edits also retain the native checks, which took 200.5 and 165.0 seconds. The experiment demonstrated a large saving for docs and no clear elapsed-time gain for engine edits.

## Integration test selection

- [x] Select integration suites on narrowly scoped PRs and include the 51 in-process tests in nightly coverage. Preserve isolated write pause checks and the required release checks (ADR-CI-CHECKS and ADR-NX-RUST-TASKS).
- [x] Compare hosted jobs for representative changes against the previous selection and verify the full suite on both architectures.

## Decisions made

- Run private CLI suites and the consumers of shared helpers as complete Cargo test targets. Keep the full set of CLI integrations for engine edits, shared fixtures and unrecognized helpers. Select the four library host cases for Node changes. A disposable checkout verified 38 path combinations, including every suite, every helper against its imports and mixed diffs.
- Collect coverage for the 51 library checks in mara-in-process. Keep the pause hook isolated. The baseline grew from 284 to 335 tests. A project assertion edit selected one case, a newly added failing test failed the check and removing cargo-affected ran all 51. The local test names matched all 618 original Mara tests after translating module paths. nx-rust still widens selection for changed inputs of the CLI.

The [hosted trial](https://github.com/convesoft/mara/actions/runs/49522758190) ran the same reads edit with the broad and narrow policies. Each architecture ran 629 and 43 functional Rust tests respectively. The longest of the six jobs fell from 193.0 to 127.7 seconds (34%) and summed job time from 923.2 to 378.2 seconds (59%). Including staggered starts within the trial, the first-to-last job spans were 412.6 and 302.1 seconds. These samples shared a runner queue and exclude baseline collection and branch protection aggregation.

Both 335-test baselines selected just the changed project test. Release checks took the longest for both narrow samples. All 23 required release checks ran for each sample on both architectures. Both full jobs per architecture together passed 828 unique Rust tests and 110 npm tests. All 618 original Mara names matched after translating module paths. Removed the temporary jobs.

## Release checks on pull requests

- [x] Select lint, WebAssembly and optimized tests by their inputs. Keep all checks on main and advisory measurements nightly (ADR-CI-CHECKS, ADR-COUNTERS-GATE-PULL-REQUESTS and ADR-NX-RUST-TASKS).
- [x] Reduce Cargo cache transfers and repeated waits in cold_counts without weakening REQ-WORK-FOLLOWS-CHANGE. Compare hosted jobs for narrow edits and check both architectures.

## Decisions made

- Run optimized tests on pull requests that touch their inputs, including the CLI and engine. Always run them on main. Keep WebAssembly checks for changes to either Rust library or the module. Validate the project and tracker on every push. The selector passed 44 local cases.
- Prepare an independent seeded project for each cold write so all eight waits overlap. An isolated optimized run took 4.15 seconds after the change and 17.62 seconds before it. The debug and 64× cases passed too.
- Save dependencies without workspace binaries. The compressed debug and optimized caches shrank from 720 and 697 MiB to 511 MiB each on x64, and from 708 and 686 MiB to 506 MiB each on ARM.

The [hosted trial](https://github.com/convesoft/mara/actions/runs/49529108404) compared both release policies for the same reads edit. Both policies shared the four functional jobs and ran 43 reads tests per architecture. The release job fell from 116.3 to 47.4 seconds on x64 and 99.5 to 34.9 seconds on ARM. The six jobs spanned 116.3 and 72.9 seconds respectively, excluding setup of the trial and aggregation. Summed runner time fell from 343.5 to 210.0 seconds. These are single samples. The full PR still ran 23 optimized tests on each architecture. Removed the temporary jobs.
