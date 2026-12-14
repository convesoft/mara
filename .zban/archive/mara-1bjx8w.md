---
title: Document reproducible local scaling checks on mixed-core Linux machines
status: done
type: task
discovered_from: mara-50hcsh
created_at: 2026-12-14T16:01:43Z
closed_at: 2026-12-14T16:17:02Z
---

The ARM review of #119 observed two CPU-time clusters for the MCP item_create control on a Linux M1. At 4× the probe took around 23 ms or 46 ms depending on where the instructions ran. Nine unpinned runs passed, but in three runs without instruction counters the slow cluster held 23, 29 and 28 of 60 samples. A previous 2.36× failure had no placement trace. Forced placement switches reproduced failures without increasing work. See the measurements in mara-50hcsh. There is no evidence for a product change.

- [x] Give contributors a verified way to choose one available CPU class before a local measurement on an asymmetric Linux host and keep that placement through Berth and Nx. Explain how to check the allowed CPUs and placement without assuming a fixed CPU numbering scheme. Preserve the ordinary command for other hosts. See REQ-NEAR-LINEAR-SCALING and ADR-SCALING-CPU-TIME.
- [x] Exercise the documented command on the M1 with the unmodified release target and record evidence. Keep the 2.3× threshold, sampling and reporting rules, CI, default scheduling and test code intact. Do not retry until passing or present the original cause as proven.

## Decisions made

- Document optional Linux placement beside the ordinary scaling command. Select allowed CPUs of one capacity before the run. Apply taskset inside exclusive Berth so Nx and its children inherit the selection.
- Keep the 2.3× limit, sampling, reporting, CI and default scheduling unchanged. The earlier failure has no placement trace, so its cause remains unknown.

## Verification

- On the Linux M1, `taskset -pc $$` showed 0-7. CPUs 0-3 had capacity 459 and CPUs 4-7 had capacity 1024. The model names were Icestorm-M1 and Firestorm-M1 respectively.
- With `cpus=4-7`, the documented `NX_DAEMON=false NX_USE_LOCAL=true berth --exclusive taskset -c "$cpus" pnpm nx run mara:test:performance --skip-nx-cache` passed once in 5m 2s. Nx skipped the cache. Nextest 0.9.152 ran the unmodified release target.
- `pgrep -af '[/]performance-.*growth_per_doubling'` found the release tests. `taskset -apc` showed 4-7 on pnpm, the Nx worker, nextest and both threads of `scaling::growth_per_doubling`.
- At half-second intervals, I sampled thread affinity and last CPU in /proc for eight scaling tests and 386 distinct Mara children, including eight MCP processes. All 2,174 observations showed affinity 4-7 and a CPU in that range.
- Fast checks passed unpinned. The full suite passed with the same 4-7 placement as the standalone run. All 33 selected release tests passed without the Nx cache, with two skipped. Mara found nothing to fix and no schema or project errors or warnings. The enforcement map and links show nine behavioral checks for scaling. The timing decision requires no separate check.
