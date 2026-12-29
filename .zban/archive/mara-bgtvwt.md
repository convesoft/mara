---
title: Represent file inputs and work counts without I/O
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
closed_at: 2026-12-28T20:33:23Z
---

Define the shared Blood values for byte spans, diagnostics, file observations, work counts and a snapshot of paths and bytes. Distinguish missing, unreadable and invalid inputs. Use host-supplied values and no ambient I/O. Enforce the package boundary, including reachable dependencies and debug operations.

Mara items: ADR-MEMORY-FILESYSTEM, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-WORK-FOLLOWS-CHANGE, REQ-UNAVAILABLE-NOT-PARTIAL, ADR-PORT-PROOF.

Check in disposable projects. Run pure tests twice with a warm cache. Verify byte handling, negative inputs and every counter. Build for wasm without host imports. Show the structural check rejects planted forbidden effects in disposable source. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-ENGINE. A package capability list alone did not prevent explicit host providers in the trial. A negative fixture must substantiate the boundary.

**Proof** In a disposable copy of eb91f398 with this change, all 31 Blood tests ran cold, and the next run took the 28 pure ones from the cache and ran the three scaling tests again. `dev blood check`, `dev verify engine` (now 84 of 84, after review added the refusals of target-dependent calls) and `dev verify blood` (99 of 99) passed. The three parts of `dev checks` passed: `dev test` with 1,110 nextest and 220 Vitest cases, `dev check` and `dev assumptions`. Snapshot construction stayed within 2.3 times the steps for each doubling from 64 to 1,024 and from 320 to 5,120 files.

**Controls** `dev verify engine` finds each planted effect, a host import, a leaked name, a scan of earlier writes and the change of sort at 256 files. A clock call added to the engine itself made it exit 1 and name the path to the clock. A compiler that nobody reviewed made it exit 2.

**Ruled out** An empty capability list does not stop a caller from supplying effects, so the check follows Blood's typed graph. The general sort of `std` changes its method above 256 items and exceeded the limit there. `std.Malformed.at` can lie inside a character, so it is no replacement for `valid_up_to` in Rust.

**Remaining proof** `mara-engine::diagnostic_memory` has no mapping row. mara-e3swe7 must first replace the sample diagnostics with those of the configuration reader and the invariants.
