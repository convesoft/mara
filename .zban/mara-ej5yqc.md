---
title: Decide what mara does when it cannot write its output
status: todo
type: task
tags:
  - maintainer
  - slop-audit
discovered_from: mara-zz9pa8
created_at: 2026-12-26T08:00:52Z
---

**Question.** What should `mara` do when it cannot write its result, for example because the disk that holds a redirected stdout is full?

**Today.** `print` in `crates/mara/src/cli.rs` ignores every write and flush error. `mara --version > /dev/full` prints nothing on stderr and exits 0. A script that saves a result with `>` then goes on with an empty or cut file (audit finding mara-src-01/f7).

**What the project settles.** No accepted requirement or decision states this case. The [operations page](../docs/hosts.mara.md#operations) says "0 for a valid result or a successful operation, 1 for an invalid result or a failed request", and that a file of `--output` that cannot be written fails with `io-error`. It says nothing of stdout.

**Options.**

1. Print `mara: error[io-error]: cannot write the output: <cause>` on stderr. Exit with 1 where the status would have been 0, and keep 1 and 2. A closed pipe, as in `mara item list | head -1`, stays silent with today's status.
2. Print the same message and keep today's status. A script that checks only the status still misses the loss.
3. Keep today's behavior and state it on the operations page.

**Recommendation.** Option 1. One consequence needs a sentence on the operations page: an edit such as `item create` is already on disk when its output fails, so status 1 does not mean that nothing changed.

- [ ] Choose an option.
- [ ] State it in an accepted item or on the operations page. For option 1 or 2, change `print` and its callers in `run`, and test both `/dev/full` and a closed pipe.
