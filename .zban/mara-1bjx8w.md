---
title: Document reproducible local scaling checks on mixed-core Linux machines
status: in-progress
type: task
discovered_from: mara-50hcsh
created_at: 2026-12-14T16:01:43Z
---

The ARM review of #119 observed two CPU-time clusters for the MCP item_create control on a Linux M1. At 4× the probe took around 23 ms or 46 ms depending on where the instructions ran. Nine unpinned runs passed, but in three runs without instruction counters the slow cluster held 23, 29 and 28 of 60 samples. A previous 2.36× failure had no placement trace. Forced placement switches reproduced failures without increasing work. See the measurements in mara-50hcsh. There is no evidence for a product change.

- [ ] Give contributors a verified way to choose one available CPU class before a local measurement on an asymmetric Linux host and keep that placement through Berth and Nx. Explain how to check the allowed CPUs and placement without assuming a fixed CPU numbering scheme. Preserve the ordinary command for other hosts. See REQ-NEAR-LINEAR-SCALING and ADR-SCALING-CPU-TIME.
- [ ] Exercise the documented command on the M1 with the unmodified release target and record evidence. Keep the 2.3× threshold, sampling and reporting rules, CI, default scheduling and test code intact. Do not retry until passing or present the original cause as proven.
