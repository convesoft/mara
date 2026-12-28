---
title: Establish audit coverage for the C implementation of BLAKE3
status: todo
type: task
priority: high
tags:
  - blood
  - maintainer
parent: mara-2h3wx1
discovered_from: mara-3kesx7
created_at: 2026-12-28T16:18:11Z
---

ADR-PORT-LIBRARIES and ADR-PORT-CHECKS require audited C implementations for checksum and transport. A Blood 0.0.25 trial on Linux x64 passed 35 known-answer cases with the [official BLAKE3 C code](https://github.com/BLAKE3-team/BLAKE3/tree/3d2992d47ca48a023da9f20dd458d1dadc3ab895/c) at 1.8.9, accepted the two pinned grammar downloads and rejected a wrong pin without writing. Those checks do not establish independent audit coverage. I found no public report identifying the exact C code and back ends covered.

I recommend obtaining an independent audit report for that implementation and reviewing the changes between its revision and the pinned build. Commission a review if the authors have no report, or choose another C implementation with documented coverage. Confirm the compiled back ends for both Linux targets and the browser. Preserve BLAKE3 and all existing digests, including REQ-SCAN-HASH. Do not waive this requirement or ship an unaudited fallback. Close with the report, revision, scope and selected build flags, and rerun the vectors, bad-pin no-write and interoperability checks.
