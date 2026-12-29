---
title: Name the cause in Blood when project init cannot read its directory
status: todo
type: task
tags:
  - slop-audit
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-jpg7cn
discovered_from: mara-zz9pa8
created_at: 2026-12-26T08:00:52Z
---

**Question.** May `project init` name the cause when it cannot read the metadata of the directory it resolved?

**Today.** `root` in `crates/mara/src/cli/init.rs` resolves the directory with `fs::canonicalize` and then calls `fs::metadata`. If the second call fails, the error reads `<path> is not a directory`, whatever the cause (audit finding mara-src-06/f4). The code is `io-error` and the exit status 1.

**When it happens.** Only when the directory disappears or becomes unreadable between the two calls. The usual causes stop earlier with the right message. For a path below a directory without search permission, `main` prints `cannot create <path>: Permission denied (os error 13)`. No input reaches the second call with an error, so no test can stay without a new hook. No test drives `cannot_create`, the message that the fix would use, from another cause either.

**What the project settles.** REQ-PROJECT-INIT covers the files, the templates and the refusal to overwrite. No accepted item states what this error says. The table of codes in the [project configuration](../docs/project.mara.md#project-configuration) gives `io-error` for "A file or directory cannot be read", which today's error already has, and says nothing of the message.

**Options.**

1. Report the metadata error through `cannot_create`, and keep "is not a directory" for a path that is another kind of file. Add a test that drives `cannot_create` with a directory without search permission. The race itself stays untested.
2. Keep the code as it is.

**Recommendation.** Option 1. It changes only the text of an error that a race can cause.

- [x] Choose an option.
- [ ] Build option 1 in Blood and test the message with a directory without search permission.

## Decision of 2026-12-29

The maintainer approved the recommended option for the Blood version alone. Rust stays unchanged. ADR-PORT-APPROVED-DIFFERENCES records it. It is built with mara-jpg7cn.
