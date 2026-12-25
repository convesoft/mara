---
title: CI fails when the grammar download hits a network error
status: done
type: bug
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-1avrq4
created_at: 2026-11-23T10:11:45Z
closed_at: 2026-12-25T12:36:18Z
---

Goal: a transient network error while CI fetches the pinned Rust grammar does not fail the job.

Context: `docs/distribution.mara.md#continuous-integration` and `ADR-CI-CHECKS` (docs/distribution.mara.md, docs/decisions.mara.md) fetch the grammar with `mara code add rust` on every run, with no retry and no cache. Run https://github.com/convesoft/mara/actions/runs/45135113220 on `7ca38c5` failed on `ubuntu-24.04-arm` in that step with `error[fetch-failed]: cannot fetch https://github.com/tree-sitter/tree-sitter-rust/releases/download/v0.24.2/tree-sitter-rust.wasm: io: failed to lookup address info`; the x64 job of the same run and the runs before and after passed. The release workflow no longer runs this step.

- [x] The step survives a transient failure: a bounded retry in the workflow, or the grammar kept in the CI cache under a key of its pin (`docs/code.mara.md#grammar-assets`: the checksum is still verified), recorded in `docs/distribution.mara.md#continuous-integration`

See REQ-ONLY-CODE-ADD-DOWNLOADS.

## Summary of Changes

Fixed by pull request #284 (`97f497c1`), tracked as mara-tj86b4. The hosts jobs and the nightly coverage restore the pinned grammars from a cache entry keyed by the pins and the catalog. After a cache miss, `.github/scripts/add-grammars.sh` tries a failed download again after 5, 20 and 60 s. Mara still checks each grammar against its pinned checksum. The task first asked for a decision in ADR-CI-CHECKS. #284 documented the behavior in the distribution page instead, and the task now says so.

Proof: `gh run view --job 160033030086 --log | grep 'Cache restored from key: grammars'` prints the restored entry. The hosts jobs of CI run 51766268467 restored the grammars from the cache on x64 and arm64. #284 records the test of the retry without a network.
