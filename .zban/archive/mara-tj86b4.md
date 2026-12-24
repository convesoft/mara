---
title: Cache the pinned grammars in CI and retry their download
status: done
type: task
created_at: 2026-12-24T22:56:03Z
closed_at: 2026-12-24T22:59:54Z
---

A failed grammar download must not fail a required check.

The hosts jobs and the nightly coverage run `mara code add rust` and `mara code add typescript` on every run and never retry. On 2026-12-24 `raw.githubusercontent.com` answered 503 to `hosts-arm` twice for [#279](https://github.com/convesoft/mara/pull/279). No test ran, and the required ARM check failed both times.

Soufflé already has its own cache entry in the same job. The grammars can have one too, because their versions and checksums are pinned and `mara code add` checks a cached copy against them.

Keep the retry in CI. A retry inside `mara code add` would change behavior for users.

See [Grammar assets](../../docs/code.mara.md#grammar-assets), [Continuous integration](../../docs/distribution.mara.md#continuous-integration) and [ADR-CI-CHECKS](../../docs/decisions.mara.md#01M82C8WTKTJW5PRD24K1XRBES).

## Acceptance

- [x] The hosts jobs and the nightly coverage restore the grammars from a cache entry keyed by their pins, and save it after a miss.
- [x] A failed download is retried with growing delays. A download that keeps failing still fails the job with Mara's error.
- [x] A run that restores the grammars downloads none.

## Summary of Changes

- The shared action `.github/actions/host-prerequisites` restores the grammars, runs `.github/scripts/add-grammars.sh`, installs Chromium and saves the grammars after a cache miss. `checks.yml` and `coverage.yml` use it.
- The script tries a failed download again after 5, 20 and 60 s.
- With no network, the script failed after four attempts on an empty cache with Mara's error, recovered when the grammars arrived between two attempts, and downloaded nothing from a full cache.
- [CI run 51682385884](https://github.com/convesoft/mara/actions/runs/51682385884) saved the entry. `pnpm run checks:fast` passes. The nightly coverage has not run with the change.
- A retry inside `mara code add` was ruled out, because it would change behavior for users.
- Mara items: ADR-CI-CHECKS is unchanged.
