---
title: Represent file inputs and work counts without I/O
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
---

Define the shared Blood values for byte spans, diagnostics, file observations, work counts and a snapshot of paths and bytes. Distinguish missing, unreadable and invalid inputs. Use host-supplied values and no ambient I/O. Enforce the package boundary, including reachable dependencies and debug operations.

Mara items: ADR-MEMORY-FILESYSTEM, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-WORK-FOLLOWS-CHANGE, REQ-UNAVAILABLE-NOT-PARTIAL, ADR-PORT-PROOF.

Check in disposable projects. Run pure tests twice with a warm cache. Verify byte handling, negative inputs and every counter. Build for wasm without host imports. Show the structural check rejects planted forbidden effects in disposable source. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-ENGINE. A package capability list alone did not prevent explicit host providers in the trial. A negative fixture must substantiate the boundary.
