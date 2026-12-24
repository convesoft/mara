---
title: Cache the pinned grammars in CI and retry their download
status: in-progress
type: task
created_at: 2026-12-24T22:56:03Z
---

A failed grammar download must not fail a required check.

The hosts jobs and the nightly coverage run `mara code add rust` and `mara code add typescript` on every run and never retry. On 2026-12-24 `raw.githubusercontent.com` answered 503 to `hosts-arm` twice for [#279](https://github.com/convesoft/mara/pull/279). No test ran, and the required ARM check failed both times.

Soufflé already has its own cache entry in the same job. The grammars can have one too, because their versions and checksums are pinned and `mara code add` checks a cached copy against them.

Keep the retry in CI. A retry inside `mara code add` would change behavior for users.

See [Grammar assets](../docs/code.mara.md#grammar-assets), [Continuous integration](../docs/distribution.mara.md#continuous-integration) and [ADR-CI-CHECKS](../docs/decisions.mara.md#01M82C8WTKTJW5PRD24K1XRBES).

## Acceptance

- [ ] The hosts jobs and the nightly coverage restore the grammars from a cache entry keyed by their pins, and save it after a miss.
- [ ] A failed download is retried with growing delays. A download that keeps failing still fails the job with Mara's error.
- [ ] A run that restores the grammars downloads none.
