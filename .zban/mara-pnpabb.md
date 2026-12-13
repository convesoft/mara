---
title: E. Apply only approved backlog dispositions
status: in-progress
type: task
parent: mara-nr89es
blocked_by:
  - mara-wxzmrg
created_at: 2026-12-13T16:52:55Z
---

Wait for D and explicit approval of the read-only triage table. The parent owns this tracker-only change. Do not claim or edit any original issue during triage.

- [ ] Use the epic's frozen list. Reconcile all 129 distinct IDs with exactly one Close, Rewrite, Merge or Keep decision each. Flag later edits, missing evidence and dependency conflicts. Review the table independently before presenting it.
- [ ] At Decide, use REQ-PROJECT-INIT, REQ-CODE-MARKER-LINKS and each row's surviving REQ or ADR to check scope. No new product contract. Check `mara-haczya` and its effect on `mara-qzp1gd`, the scraper helper proposal `mara-s25f1s` and explicit engineering work such as `mara-7h4z9f`. A stale reference alone does not make work obsolete.
- [ ] After approval, use zban only. Preserve history, tags and unresolved checks. Cancel obsolete work with reasons, reserve done for proven completion, rewrite stale references, and transfer remaining obligations and dependencies to merge destinations before closing duplicates. Keep untouched rows byte-identical. Never force a closure.
- [ ] **Unit** Compare approved rows to `git diff --name-status <base>...HEAD` and `zban show <id>` on each changed issue. Require zero unauthorized paths, duplicate dispositions, lost blockers or unintended changes in readiness. Run `pnpm nx run cargo-workspace:zban-check` with exit 0.
- [ ] **Live** Re-read the affected parents, destinations and blocked issues with zban. Compare `zban list --ready` before and after against the approved dependency effects. Record any held rows. Confirm no release work became ready by accident.
- [ ] **Perf** Compare trunk and head with the epic's full checks. Require zero changes outside `.zban/` and no CPU growth above 2.3× per doubling.

The operator approved the consolidation and asked to prune further. Preserve release prerequisites, credible bugs, safety and unresolved maintainer decisions. Group related checks under one outcome and archive speculative work with the condition for reconsidering it. Count the release epic and decision reviews separately from engineering work.
