---
title: Decide what project convert does with a .gitignore that is no regular file
status: cancelled
type: task
tags:
  - maintainer
  - slop-audit
discovered_from: mara-3k07ma
created_at: 2026-12-26T08:44:38Z
closed_at: 2026-12-29T13:41:08Z
---

**Question.** What should `mara project convert` do in a directory whose `.gitignore` is a symbolic link or another entry that is no regular file?

**Today.** The conversion reads such a `.gitignore` as absent and says nothing (`crates/mara/src/convert/discover.rs`). Mara 0.3.0 follows the link and applies the patterns. Observed with the 0.3.0 and current binaries on small projects that 0.3.0 calls valid:

| Layout | 0.3.0 | Conversion today | `project validate` after it |
| --- | --- | --- | --- |
| Link whose patterns match no document | Reads every document | Correct, exit 0 | `symbolic-link` at `.gitignore` |
| Link whose patterns ignore `out/b.mara.md` | Leaves `out/b.mara.md` out | Rewrites `out/b.mara.md`, exit 0 | `symbolic-link` at `.gitignore` |
| Dangling link | Reads every document | Correct, exit 0 | `symbolic-link` at `.gitignore` |
| Directory named `.gitignore` | Reads every document | Correct, exit 0 | `io-error` at `.gitignore` |

Since mara-3k07ma, a project with a directory whose name is not UTF-8 gets a second walk, which looks only for the documents that 0.3.0 read below such a directory. That walk follows a link to a regular file, as 0.3.0 did, so a document that the linked patterns ignore refuses nothing. What the conversion rewrites does not change.

**What the project settles.** The pages disagree. "Conversion mapping" says "Documents are found as 0.3.0 found them", with "`.gitignore` files applied", which means following the link. It also says that symbolic links "are skipped, as in the input inventory". "Project inputs" says that a `.gitignore` that is a link or no regular file "is an error at its path, and nothing in its directory or below is an input". A refusal stops three of the four layouts, which convert correctly today.

**Options.**

1. Refuse with `symbolic-link` or `io-error` at the `.gitignore`, as every other command reports it, but only where a document would be converted in its directory or below. The user puts the file itself there, which the converted project needs anyway.
2. Follow the link and apply its patterns, as 0.3.0 did. No project is refused, but the conversion then reads through a link, which no other command does.
3. Convert as today and add an entry to the conversion report. The ignored document is still rewritten.

A FIFO or a device needs a refusal under each option, because opening one can block, as it did in 0.3.0. Below a directory with such a `.gitignore`, the conversion also leaves out a document whose directory name is not UTF-8 without a word.

**Recommendation.** Option 1. It writes nothing before the user has fixed what the converted project rejects, and it never rewrites a document that 0.3.0 ignored.

- [ ] Choose an option and state it under "Conversion mapping".
- [ ] Change `crates/mara/src/convert/discover.rs` and add a test for each layout.

## Reasons for Cancelling

The maintainer decided on 2026-12-29 to change nothing. The converter stays only in Rust, and defects of Rust are not fixed. Accepted risk: the conversion can rewrite a document that a linked .gitignore ignores.
