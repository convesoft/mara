---
title: Tests fail without naming the cause when a directory above TMPDIR is a Mara project
status: todo
type: bug
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:33Z
---

Several tests need a directory that belongs to no project. If any directory above `TMPDIR` holds `.mara/config.toml`, they fail with messages about sessions and refusals, and none names the stray project. This happened when a changed build ran `project init` in the temporary directory, and it took a search to find the reason.

```sh
dir=$(mktemp -d "$TMPDIR/agent.XXXXXXXX")
target/debug/mara --no-daemon --project "$dir" project init --template lean
mkdir "$dir/t"
TMPDIR="$dir/t" cargo nextest run -p mara --no-fail-fast --test mcp --test daemon
```

Two tests of `mcp` and seven of `daemon` fail, for example `guide::outside_every_project_only_initialization_is_named` and `browser::the_listener_outlives_the_idle_period_and_ends_with_stop`. A typical message is `assertion failed: browser.test.sessions().is_empty()`.

Cause: the tests create their directories below `std::env::temp_dir()`, and Mara finds a project from the working directory upward.

See ADR-TEST-SUPPORT-MODULES in [decisions](../docs/decisions.mara.md).

Checked: reproduced at `9c3a8261`. The tests are the same at `ac3da879`.

- [ ] A test that needs a directory outside every project fails first with the path of the project it found
- [ ] The check is in `crates/mara/tests/support/`, and the suites `mcp` and `daemon` use it
