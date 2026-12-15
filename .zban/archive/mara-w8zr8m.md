---
title: Review release scripts and the scope of dry runs
status: done
type: task
tags:
  - maintainer
  - question
related:
  - mara-9a1zjp
  - mara-9r3bqr
discovered_from: mara-23j2h9
created_at: 2026-11-25T11:40:26Z
closed_at: 2026-12-15T16:19:44Z
---

Goal: the maintainer confirms or overturns a departure from the reference repositories in how the release workflow is written.

Context: zban and nx-rust keep the shell of their release workflows inline in the workflow file, with no tests. mara-23j2h9, filed by the audit after rc.1 and named in the kickoff prompt of the rc.2 slice, moved every step of `.github/workflows/release.yml` that did more than run a target or an action into scripts under `.github/scripts/`, with tests in `packages/mara-npm/tests/` that run the real scripts against loopback stubs of npm's registry and GitHub's API (`mara-npm:test`, part of `pnpm run checks`). The reason: Publish, Registry check and Tag run in no dry run, so before this their first execution was the publication itself, and the audit of the move found exit statuses that the inline shell discarded (a failed `jq` read as an empty list). `docs/distribution.mara.md#release-workflow` and `ADR-DISPATCHED-RELEASE` (docs/distribution.mara.md, docs/decisions.mara.md) record it.

1. Keep the scripts and their tests (current approach since mara-23j2h9, pending maintainer confirmation).
2. Move the shell back inline, as in the references, and drop the tests. Undo: one issue that inlines the scripts; the fixes found by the tests stay.

- [x] Record the delegated decision on keeping the release scripts and their tests.

## mara-9r3bqr

Keep dispatch manual unless the maintainer requests a dry run for pull requests that touch release inputs. The earlier estimate was about 30 minutes on four runners per run. CI runs checks but leaves packaging to the release workflow.

- [x] Record the delegated decision on manual dry runs for release builds, packing, installation and the GLIBC floor, and whether to add selective pull request runs.

See ADR-CI-CHECKS.

## Decisions made

The orchestrator settled both questions for stable 0.4.0 under delegated maintainer authority. Neon High independently verified the decisions. This review grants no publication approval or waiver.

- Keep the release scripts and their tests. Dry runs skip Publish, Registry check and Tag. The tests exercise failures and retries against loopback services and a disposable Git remote, including recovery of interrupted uploads.
- Keep manual rehearsals and defer selective pull request dry runs. Prepare rejects tagged or published versions between releases. CI and the dry run must both pass on the exact version commit on `main`.

[ADR-DISPATCHED-RELEASE](../../docs/decisions.mara.md#01M82C8WTKPTQCXJQT024J3GP5) records the rationale. The workflow and its triggers stay unchanged.

## Verification

- Checked the release workflow, Prepare, CI job selection and tests for partial publication, registry errors, tag conflicts and interrupted uploads.
- Mara found nothing to fix. Schema and project validation passed without warnings. Neither ADR requires an enforcement link. The enforcement map showed no missing or unavailable checks.
- `zban check`, `berth pnpm run checks:fast` and `berth --exclusive taskset -c 0-7 pnpm run checks` passed. All 118 npm tests passed. The optimized suite passed 34 tests and skipped four.
