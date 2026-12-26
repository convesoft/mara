---
title: library_timing fails on a busy machine although it reserves every test slot
status: todo
type: bug
tags:
  - slop-audit
discovered_from: mara-zfn4jg
created_at: 2026-12-26T11:29:31Z
---

`mara::hosts library_timing` allows the event loop of a Node process a wait of at most 200 ms while a validation runs. On code that did not change it measured 213 ms on a 4-core laptop under load, and 221 ms while another checkout on the machine ran its tests. Alone it passes, with waits near 15 ms.

`.config/nextest.toml` gives the test every slot and the last place of its own run. That does not hold back work outside the run, such as another checkout. The assertion is at `crates/mara/tests/hosts/node/library/timing.test.ts:77`.

There is no command that shows it every time: the failure depends on other work on the machine.

mara-zfn4jg gave the test its slots. See REQ-NODE-LIBRARY and ADR-NODE-VALIDATION-TIMING in [hosts](../docs/hosts.mara.md), and "Continuous integration" in [distribution](../docs/distribution.mara.md).

Checked: the two measurements are from pull requests of the cleanup. They were not repeated for this issue. The test and its settings are unchanged at `ac3da879`.

- [ ] The test tells a blocked event loop from a process that got no CPU, for example by a control timer in a second process or by the CPU time of the thread
- [ ] It still fails when the validation runs on the event loop
- [ ] The limit of 200 ms is not raised
