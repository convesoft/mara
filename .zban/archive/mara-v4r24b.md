---
title: File the last observations of the cleanup as issues
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-26T22:10:36Z
closed_at: 2026-12-26T22:19:18Z
---

Goal: every defect and open decision that the last pull requests of the cleanup met and did not settle is an issue that someone can pick up without their reports, or this issue says why it needs none.

Context: the pull requests up to #432 left 14 notes outside the scope of each. No code, test or page of `docs/` changes here, and no Mara item.

- [x] Check each note against `main`
- [x] File it, add it to the issue that tracks it already, or give the reason for neither
- [x] `zban check` passes

## Summary of Changes

The 14 notes were checked against `main` at `40e41cec`. 12 became 11 new issues, because the two about the Soufflé build scripts have one reason to wait. One was added to mara-ag4ees. One was added to mara-6146fq, which now holds every rule finding that waits and the decision of 2026-12-26 to change no rule file in this cleanup. None was dropped.

- Defects and missing tests: mara-gpeas9, mara-sxv883, mara-5drj7w, mara-nh6kbh, mara-0nqjxz, mara-dk04ka, mara-awqw9e.
- Deferred until the next rebuild of Soufflé: mara-8r4jtg.
- Questions for the maintainer: mara-1z08ze, mara-ep1jnq, mara-stp20c.

Corrections to the notes:

- The list of guards that need a type has 24 entries. 21 were skipped whole, and three were applied in part and leave a rest.
- `mara:test --test <suite>` does select one suite. Only an argument after `--` makes the task run all of them.

Proof: `zban check` reports no problem. The breaks behind mara-gpeas9, mara-nh6kbh and mara-awqw9e ran in a scratch clone.

Ruled out: one issue for all gaps in the workflow tests, because the required check, the release steps and the reused dry run each have their own fix.
