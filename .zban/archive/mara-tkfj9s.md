---
title: Refresh reviewed pull requests with GitHub App workload federation
status: done
type: task
created_at: 2026-12-22T20:05:53Z
closed_at: 2026-12-22T20:34:12Z
---

Keep automatic updates limited to same-repository pull requests that the orchestrator has selected for auto-merge. Keep merge authority with the orchestrator and preserve affected checks. This changes integration tooling only.

- [x] Configure a private GitHub App and trust only the branch updater on main through OIDC.
- [x] Update one eligible stale branch at a time and let the existing pull request checks verify it.
- [x] Verify eligibility, conflicts and the up-to-date path, then run the repository checks.

## Decisions made

Use the existing pull request checks in ADR-CI-CHECKS. Only an opt-in by the configured GitHub account qualifies. Use a read-only app token for a manual dispatch. The first live authentication requires the trusted workflow on main.

## Local checks

`pnpm run checks` and `actionlint .github/workflows/update-branches.yml` passed on the base that includes #200. The six updater tests cover selection and failure paths. The OIDC policy excludes the pull request branch.

## Summary of Changes

Merged [#201](https://github.com/convesoft/mara/pull/201) and installed the private convesoft-automation app on Mara. The [push run](https://github.com/convesoft/mara/actions/runs/51162755328) and [manual dispatch](https://github.com/convesoft/mara/actions/runs/51162869047) both authenticated with OIDC and revoked the token. The dispatch requested read-only access. Neither run found an eligible branch. The conditional update path passed the local tests.

Enabled strict status checks and repository auto-merge. `gh api repos/convesoft/mara/rules/branches/main` confirmed both architecture checks. The squash-only rule and all other protections stayed in place.
