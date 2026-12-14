---
title: E. Apply only approved backlog dispositions
status: done
type: task
parent: mara-nr89es
blocked_by:
  - mara-wxzmrg
created_at: 2026-12-13T16:52:55Z
closed_at: 2026-12-13T20:13:29Z
---

Wait for D and explicit approval of the read-only triage table. The parent owns this tracker-only change. Do not claim or edit any original issue during triage.

- [x] Use the epic's frozen list. Reconcile all 129 distinct IDs with exactly one Close, Rewrite, Merge or Keep decision each. Flag later edits, missing evidence and dependency conflicts. Review the table independently before presenting it.
- [x] At Decide, use REQ-PROJECT-INIT, REQ-CODE-MARKER-LINKS and each row's surviving REQ or ADR to check scope. No new product contract. Check `mara-haczya` and its effect on `mara-qzp1gd`, the scraper helper proposal `mara-s25f1s` and explicit engineering work such as `mara-7h4z9f`. A stale reference alone does not make work obsolete.
- [x] After approval, use zban only. Preserve history, tags and unresolved checks. Cancel obsolete work with reasons, reserve done for proven completion, rewrite stale references, and transfer remaining obligations and dependencies to merge destinations before closing duplicates. Keep untouched rows byte-identical. Never force a closure.
- [x] **Unit** Compare approved rows to `git diff --name-status <base>...HEAD` and `zban show <id>` on each changed issue. Require zero unauthorized paths, duplicate dispositions, lost blockers or unintended changes in readiness. Run `pnpm nx run cargo-workspace:zban-check` with exit 0.
- [x] **Live** Re-read the affected parents, destinations and blocked issues with zban. Compare `zban list --ready` before and after against the approved dependency effects. Record any held rows. Confirm no release work became ready by accident.
- [x] **Perf** Compare trunk and head with the epic's full checks. Require zero changes outside `.zban/` and no CPU growth above 2.3× per doubling.

The operator approved the consolidation and asked to prune further. Preserve release prerequisites, credible bugs, safety and unresolved maintainer decisions. Group related checks under one outcome and archive speculative work with the condition for reconsidering it. Count the release epic and decision reviews separately from engineering work.

## Summary of Changes

- At 22b3d62, all 129 originals from fdcc2f1 have a disposition. We cancelled 37 proposals, consolidated 34 records into open issues, rewrote 46 and kept 12 byte-identical. No held rows. The archives preserve the old bodies, reasons and destinations. All 63 unchecked items from consolidated records have corresponding checks in their destinations.
- The 58 open records comprise 40 engineering tasks, 17 maintainer records and the release epic. Nine tasks can start. Thirty engineering tasks remain deferred and mara-a4m588 remains blocked.
- The six read-only slices covered the code, history and lean contracts. Independent review before approval identified the readiness effects, versioned npx transfer, stale daemon path and dependency wording. We corrected them before applying the consolidation. Independent Claude review of ece977f..1770b4f confirmed all 129 dispositions, the transfers and the publication blockers. It found two checks missing from their destination issues. At 22b3d62 we verified the staged macOS npx scenario in mara-ag4ees and linked the 16× and 64× warm daemon reads after one edit in mara-4dr2p2 to the reopen condition in mara-hh81bw. These are future release checks, not results from the current run.

## Decisions made

- Keep active data-loss, correctness and release work. Group checks by outcome and cancel obsolete work, organizational changes and speculative optimizations with reasons. The seven decision logs retain their historical IDs. Use `git show 22604cd:<path>` for the pre-migration documents and `git show fdcc2f1:.zban/<id>.md` for the original tracker entry.
- Cancel mara-haczya after both proof transfers. Require a staged versioned npx check in mara-a4m588 and a published registry check in mara-qzp1gd, including CLI, MCP, daemon and bundled Soufflé without lifecycle scripts or an external toolchain. The check remains outstanding. Keep mara-7h4z9f deferred for explicit engineering. Owned fixtures made the scraper requested by mara-s25f1s obsolete.

## Verification

- Unit. Checked `git diff --name-status --no-renames ece977f...22b3d62` against the frozen set and re-read all 129 records with `zban show --json`. Only expected tracker paths changed. Parent, priority, tags and prerequisite lists matched. Each transfer has a linked destination. `pnpm nx run cargo-workspace:zban-check` exited 0.
- Live. Compared both `zban list --ready --json` sets. Clearing the parent made mara-0xx0r9, mara-332wqc, mara-5mafg9, mara-8zm9hk, mara-9m5qx8, mara-a4rbz4, mara-j4preg, mara-w7amcb and mara-zfn4jg eligible. The tracker also lists mara-4dr2p2 and mara-zq6awt, which retain their restrictions. No other survivor gained readiness. mara-ag4ees still depends on mara-4dr2p2 and mara-a4m588. Publication in mara-chjvk9 retains all 15 direct blockers and requires the maintainer.
- Perf. `pnpm run checks:fast` and `berth --exclusive pnpm run checks` exited 0. Baseline 9d74ad1 and 22b3d62 both passed 32 selected release tests with two skipped. The uncached performance run includes `cold_counts`, `growth_per_doubling` and `warm_daemon_growth_per_doubling`. No work counter or 2.3× growth violation. This tracker change does not affect the product.
