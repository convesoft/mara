---
title: Benchmark mara beside another executable
status: in-progress
type: task
priority: high
tags:
  - blood
  - performance
related:
  - mara-2h3wx1
discovered_from: mara-f4cgt2
created_at: 2026-12-28T13:45:52Z
---

**Outcome.** One command times `mara` beside any other executable with the same command line, so a port to Blood can be compared with the Rust version while it is written.

Mara measures work counts, scaling ratios and the time limits of REQ-TIME-BUDGETS, each for the Rust build alone. The port of zban had `dev benchmark cli NAME=PATH`, and the maintainer asked for the same here.

Mara items: ADR-BENCHMARK-CLI.

- [ ] `dev benchmark cli [NAME=PATH...]` times the release build and each named executable on generated projects.
- [ ] Every executable gives the output and files of the release build before any of them is timed.
- [ ] It covers cold commands, code with a grammar, a write and a read from a running daemon, with time and peak memory.
- [ ] A slower and a wrong executable show as such.
