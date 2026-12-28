---
title: Benchmark mara, its Node addon and its browser module beside other builds
status: done
type: task
priority: high
tags:
  - blood
  - performance
related:
  - mara-2h3wx1
discovered_from: mara-f4cgt2
created_at: 2026-12-28T13:45:52Z
closed_at: 2026-12-28T14:08:41Z
---

**Outcome.** One command times `mara` beside any other executable with the same command line, so a port to Blood can be compared with the Rust version while it is written.

Mara measures work counts, scaling ratios and the time limits of REQ-TIME-BUDGETS, each for the Rust build alone. The port of zban had `dev benchmark cli NAME=PATH`, and the maintainer asked for the same here.

The Node addon and the browser module move to Blood too, after the executable (ADR-PORT-HOSTS), so they need the same comparison.

Mara items: ADR-BENCHMARK-CLI, ADR-PORT-HOSTS.

- [x] `dev benchmark cli [NAME=PATH...]` times the release build and each named executable on generated projects.
- [x] Every executable gives the output and files of the release build before any of them is timed.
- [x] It covers cold commands, code with a grammar, a write and a read from a running daemon, with time and peak memory.
- [x] A slower and a wrong executable show as such.
- [x] `dev benchmark addon` and `dev benchmark browser` do the same for the Node addon and the browser module.

## Summary of Changes

- `reference/benchmark.mjs` is `dev benchmark cli`, and `reference/benchmark-hosts.mjs` is `dev benchmark addon` and `dev benchmark browser`. They share `reference/timing.mjs`, and `reference/support.mjs` with `dev verify cli`.
- ADR-BENCHMARK-CLI and ADR-PORT-HOSTS hold the decisions. mara-ne9n00 holds the suite `hosts` for a port.

Proof, on 2026-12-28:

- `dev benchmark cli`, `addon` and `browser` with the published 0.4.1-rc.5 beside this checkout: exit 0. The largest difference in a median at 200 and 3,200 items was 6%, 7% and 5%. In earlier runs of `cli` it was up to 8%.
- Debug builds show as slower: 1.1 to 4.7 times for the addon and 1.2 to 3.7 times for the browser module. An executable that was slowed on purpose showed as slower too.
- Refused before any timing: a wrong answer, an old answer after an edit, calls that avoid the daemon, an addon without its `mara`, the release 0.4.0, which cannot read the project, and an unknown case.
- `dev checks` and `dev verify cli`: exit 0.

Ruled out:

- Sending the MCP requests of a session all at once. Mara then answers in parallel, which no agent asks for.
- Hyperfine for the hosts. It would time the start of Node or Chromium.
- The four exports of the browser module, called from Node. Users call the package in a browser, where the workers and Soufflé's module count too.
- The memory of the browser module. It belongs to a worker that does not expose it.
