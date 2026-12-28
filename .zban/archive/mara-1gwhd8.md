---
title: Establish audit coverage for the C implementation of BLAKE3
status: done
type: task
priority: high
tags:
  - blood
  - maintainer
parent: mara-2h3wx1
discovered_from: mara-3kesx7
created_at: 2026-12-28T16:18:11Z
closed_at: 2026-12-28T17:18:55Z
---

ADR-PORT-LIBRARIES and ADR-PORT-CHECKS require audited C implementations for checksum and transport. A Blood 0.0.25 trial on Linux x64 passed 35 known-answer cases with the [official BLAKE3 C code](https://github.com/BLAKE3-team/BLAKE3/tree/3d2992d47ca48a023da9f20dd458d1dadc3ab895/c) at 1.8.9, accepted the two pinned grammar downloads and rejected a wrong pin without writing. Those checks do not establish independent audit coverage. I found no public report identifying the exact C code and back ends covered.

I recommend obtaining an independent audit report for that implementation and reviewing the changes between its revision and the pinned build. Commission a review if the authors have no report, or choose another C implementation with documented coverage. Confirm the compiled back ends for both Linux targets and the browser. Preserve BLAKE3 and all existing digests, including REQ-SCAN-HASH. Do not waive this requirement or ship an unaudited fallback. Close with the report, revision, scope and selected build flags, and rerun the vectors, bad-pin no-write and interoperability checks.

**Decision** After reviewing the unaudited status of Blood’s implementation, the maintainer chose the built-in std.hash.Blake3 of Blood 0.0.25. ADR-PORT-LIBRARIES records the exception. It applies only to BLAKE3. The earlier recommendation to find or commission a C audit is superseded. The TLS implementation still requires an audit.

- [x] Decide which implementation to use and whether the audit exception is acceptable.

The installed Mara read back the updated Accepted decision with its original MID. The Epic question remains checked. Confirmed that zban 39e87f6e compares file bytes directly in src/files.blood and does not provide an audited runtime hash. mara-4q8znw owes exact digest and interoperability tests, and mara-19zxmv owes wrong-pin refusal and cache checks. This closes the decision, without claiming those implementations pass.
