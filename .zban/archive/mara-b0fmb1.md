---
title: Limit stable 0.4.0 notes to the rewrite and explain upgrades
status: done
type: task
parent: mara-qzp1gd
blocked_by:
  - mara-wca0jn
discovered_from: mara-t71trn
created_at: 2026-12-15T12:54:42Z
closed_at: 2026-12-15T13:40:08Z
---

Nx starts stable notes at `v0.3.0`. That range includes changes through `d7f0e73` that 0.4.0 does not ship. Use Git ancestry, since the historical entry counts differ. Keep author lookups off per mara-wca0jn.

- [x] Record the stable boundary in ADR-DISPATCHED-RELEASE and resolve the notes question in `docs/distribution.mara.md`. Exclude `d7f0e73` and its ancestors. Retain eligible rewrite changes across both release candidates. Preserve other versions' ranges.
- [x] Link the migration steps. Tell 0.3.0 users to back up first, stop old clients, convert and validate before cleanup. State the Node 26.1.0 and Linux x64 and arm64 glibc 2.35 minimums. Tell macOS arm64 users to pin `@convesoft/mara@0.3.0` exactly and keep their projects unconverted until native support returns.
- [x] In a disposable repository with stubbed remotes, compare the proposed notes, first publication and recovery with the correct tag but no release. Assert identical notes, including upgrade guidance and credits. Include changes on both sides of the boundary. Verify that a retry preserves an existing release and its notes. Leave historical tags and releases untouched.

## Decisions made

- For 0.4.0 alone, pass the full SHA of `d7f0e73` to Nx as `--from`. Share the command across preview, publication and recovery. Starting at the previous stable tag includes 29 discarded changes. Starting at either release candidate omits part of the rewrite.
- Extend the Nx version heading with the upgrade steps and omit the current date for 0.4.0 so a retry on another day reproduces the preview. Keep Nx's change list, name credits and disabled author lookups.

## Summary of changes

Updated ADR-DISPATCHED-RELEASE and closed the distribution question. The notes link to the tagged migration guide and state the platform limits, macOS pin and conversion order.

Nx 24.0.6 in a disposable repository produced identical notes for preview, first publication and recovery. The bare remote received only the intended tag in one push. The GitHub stub kept edited notes on retry. Other stable and RC previews used their usual ranges. No real release ran.

Both `pnpm run checks:fast` and the exclusive `pnpm run checks` passed, including 113 npm tests and 34 performance tests. Mara project fix found nothing to change. Schema and project validation passed. All 120 enforcement entries and the relevant enforcement links showed no missing or unavailable proof.
