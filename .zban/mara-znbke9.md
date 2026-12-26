---
title: The scaling tests pass when part of the CPU time they measure is missing
status: todo
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T11:29:31Z
---

The scaling tests protect the promise that work grows almost linearly with the size of a project. Two of them still pass when the clock of the test's own thread always gives zero, and no test covers the calculation that judges the growth. A mistake in the measurement could therefore hide a real slowdown.

Break it to see it: let `cpu_time::read` (`crates/mara/tests/performance/cpu_time.rs:30`) return `Duration::ZERO` and run `pnpm nx run mara:test:performance --skip-nx-cache`. `prime_growth_per_doubling` and `warm_daemon_growth_per_doubling` still pass.

Cause: `now` adds the time of the reaped child processes to that of the thread. The time of the children comes from `wait4`, so the sum stays above zero. The comparison with the limit is inside `check_growth_after` (`crates/mara/tests/performance/scaling.rs:389-436`), together with the runs it times, so nothing can call it with known times.

See REQ-NEAR-LINEAR-SCALING in [performance](../docs/performance.mara.md) and ADR-SCALING-CPU-TIME in [decisions](../docs/decisions.mara.md).

Checked: the break was run while the performance tests were merged, not repeated here. The code was read at `ac3da879`.

- [ ] A test gives the judgement known times: one growth just below the limit passes, and one just above it fails
- [ ] A clock that stands still makes both named tests fail
- [ ] `LIMIT` and `MARGIN` stay as they are
