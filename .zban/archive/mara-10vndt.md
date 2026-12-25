---
title: The local baseline refresh accepts "stored nothing" even when a test failed
status: done
type: bug
priority: low
discovered_from: mara-848c1a
created_at: 2026-12-25T08:41:46Z
closed_at: 2026-12-25T09:52:26Z
---

## Goal

`scripts/refresh-coverage-baseline.sh` counts a refresh as done only when every test it ran passed.

## Context

- The script accepts a failed refresh by two messages: "refusing to overwrite stored coverage" and "and stored nothing". The baseline is intact in that case.
- The review of pull request #285 found, from the source of the pinned cargo-affected (`c21ef98`), that it checks for empty coverage before it passes on nextest's exit status. So when a selected test fails and none yields coverage, both messages still appear.
- `.github/workflows/coverage.yml` now also requires nextest's summary to count as many passed tests as tests run. The script does not.
- Impact here is small: the baseline stays as it was, and only the record of the last refresh moves on. A failing test on `main` goes unreported by this script, which is not its job, but the refresh should not call itself done.

## Tasks

- [x] Require the same summary in the script before it accepts the failure
- [x] Exercise the branch with a failing test in a throwaway repository, as the script's other branches were

## Summary of Changes

- The script accepts a refresh that stored nothing only if nextest's last summary counts as many passed tests as tests run, with the same check as `coverage.yml`. Otherwise it exits 1 and leaves `refreshed-commit` as it was. The page Distribution says so.
- Proof: a throwaway repository with the real cargo-affected (`c21ef98`) and nextest, where a test that calls `_exit` yields no coverage. A stand-in for pnpm printed nx-rust's message. With a failing test the old script exited 0 and moved the record, and the new one exits 1 and keeps it. With a passing test both exit 0. The check also reads a coloured summary, and rejects a cancelled run and a log without a summary.
- nx-rust 1.0.0-rc.8 prints "and stored nothing" whenever cargo-affected exits 1 with an unchanged database (`coverage-baseline.js`), so its message does not tell a failed test apart.
- Not run: a failing test through the real nx-rust target in the main checkout.
- Mara items: none.
