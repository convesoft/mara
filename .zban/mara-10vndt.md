---
title: The local baseline refresh accepts "stored nothing" even when a test failed
status: in-progress
type: bug
priority: low
discovered_from: mara-848c1a
created_at: 2026-12-25T08:41:46Z
---

## Goal

`scripts/refresh-coverage-baseline.sh` counts a refresh as done only when every test it ran passed.

## Context

- The script accepts a failed refresh by two messages: "refusing to overwrite stored coverage" and "and stored nothing". The baseline is intact in that case.
- The review of pull request #285 found, from the source of the pinned cargo-affected (`c21ef98`), that it checks for empty coverage before it passes on nextest's exit status. So when a selected test fails and none yields coverage, both messages still appear.
- `.github/workflows/coverage.yml` now also requires nextest's summary to count as many passed tests as tests run. The script does not.
- Impact here is small: the baseline stays as it was, and only the record of the last refresh moves on. A failing test on `main` goes unreported by this script, which is not its job, but the refresh should not call itself done.

## Tasks

- [ ] Require the same summary in the script before it accepts the failure
- [ ] Exercise the branch with a failing test in a throwaway repository, as the script's other branches were
