---
title: Decide whether project convert refuses an unlistable directory below a name that is not UTF-8
status: cancelled
type: task
tags:
  - maintainer
  - slop-audit
discovered_from: mara-3k07ma
created_at: 2026-12-26T09:18:40Z
closed_at: 2026-12-29T13:41:09Z
---

**Question.** Should `mara project convert` refuse a project in which it cannot list a directory whose name, or the name of a directory above it, is not UTF-8?

**Today.** The conversion refuses a project with `io-error` when it cannot list any other directory that no `.gitignore` ignores, whatever the include patterns say. It skips such a directory without a word when the path is not UTF-8 (`unreadable` in `crates/mara/src/convert/discover.rs`). A document there would be left out. Mara 0.3.0 failed on every directory it could not list.

**What stands against a refusal.** A project converts today with an unreadable directory such as `caf\xe9/` that no include pattern reaches. A refusal stops it. Limiting the refusal to directories that a pattern can reach was tried in mara-3k07ma and dropped. `globset` does not say whether a pattern can match below a directory, and each approximation either refused an unrelated directory or missed a real one.

**Options.**

1. Refuse with `io-error`, as for every other directory.
2. Keep skipping it, and say so under "Conversion mapping".

**Recommendation.** Option 1. The rule is then one for all directories, 0.3.0 failed there too, and the user can make the directory readable or ignore it.

- [ ] Choose an option and state it under "Conversion mapping".
- [ ] For option 1, report the error in `unreadable` and add a test.

## Reasons for Cancelling

The maintainer decided on 2026-12-29 to change nothing. The converter stays only in Rust, and defects of Rust are not fixed. Accepted risk: a document below an unreadable directory whose name is not UTF-8 is left out without a word.
