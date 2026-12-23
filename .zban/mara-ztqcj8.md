---
title: The shell grammar test fails when the grammar does not load in time
status: todo
type: bug
discovered_from: mara-na43ff
created_at: 2026-12-23T12:28:54Z
---

Goal: `shell::shell_functions_own_their_markers` in crates/mara/tests/code/shell.rs passes on a busy machine.

Seen on 2026-12-23 at main 9720fac merged into the branch of mara-na43ff, in a debug build on a 4-core machine shared with other agents (load average 10). `get scripts/smoke.sh:4` gave the owning file through the daemon, while the direct run reported `unavailable-grammar` for shell and gave the basic result. Two later runs of the test alone passed in 38 s and 51 s, against 2 s to 7 s for the tests of other grammars.

Likely cause, not confirmed: each direct run compiles the 1.3 MB Bash module, and that compile passes the 10 s load limit under load.

- [ ] Measure how long the grammar takes to load in debug and release builds.
- [ ] Keep the test from depending on machine load. If a release build comes near the limit too, decide what a user should see.
