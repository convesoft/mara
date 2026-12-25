---
title: Merge reviewed pull requests without requiring the latest main
status: done
type: task
created_at: 2026-12-25T11:24:26Z
closed_at: 2026-12-25T11:27:07Z
---

The `Protect main` ruleset required up-to-date branches, so a GitHub App merged `main` into each stale pull request and its checks ran again. 19 of the 30 pull requests merged before 2026-12-25 11:20 UTC contain at least one such update. The maintainer chose to stop requiring the latest `main`. This changes ADR-CI-CHECKS.

- [x] Turn off `strict_required_status_checks_policy` in the `Protect main` ruleset.
- [x] Remove the branch updater workflow, its script and its tests.
- [x] Record the decision in ADR-CI-CHECKS and update the hand-in rules and the CI documentation.

## Summary of Changes

`strict_required_status_checks_policy` is `false` in the ruleset. A comparison of the ruleset before and after shows no other change except `updated_at`. The updater workflow, its script, its six tests and their Nx inputs are gone. ADR-CI-CHECKS records the decision. The agent that follows a pull request now also follows the CI run of its commit on `main`.

`pnpm run checks:fast` passed, including `mara project validate` and `zban check`.

Ruled out: keeping the up-to-date requirement with the updater, because most pull requests repeated their checks, and a merge queue, because it adds a check to every merge.

Left for the maintainer after the merge: the repository variables `MARA_UPDATER_CLIENT_ID` and `MARA_UPDATER_ACTOR_ID`, the Actions event policy for the updater workflow, and the `convesoft-automation` app.
