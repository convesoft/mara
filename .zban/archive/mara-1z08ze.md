---
title: Decide whether types should carry the invariants of 24 remaining guards
status: cancelled
type: task
priority: low
tags:
  - slop-audit
  - maintainer
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
closed_at: 2026-12-29T13:41:09Z
---

**Question for the maintainer:** should types be added so that these guards against states that cannot occur can go? #421 and #426 removed the guards that needed no new type. They kept these, because removing one without the type needs an `expect`, an index or an unchecked subtraction, which turns a quiet fallback into a possible panic. Adding a type is a design change.

The two pull requests skipped 21 findings for this reason. Three more were applied in part, and what is left of them is listed too, marked "rest".

## Recommendation

Decide per type. None is urgent: each guard is a quiet fallback today.

## The list

Lines are those of `40e41cec`. In `crates/mara/src`:

- `cli/author/session.rs:192` (mara-src-02/f4): a `CodeEdit` that carries the basis of its file
- `cli/code.rs:627` (mara-src-03/f6): a configuration parser that returns the `&str` it checked
- `cli/daemon/server/http.rs:196` (mara-src-05/f8): an `Access` that is not optional in a daemon that listens for browsers
- `cli/read.rs:172` (mara-src-07/f9): a valid project type that holds its `Schema` and its path
- `convert.rs:73` (mara-src-10/f5): a `&'static str` code in the diagnostics of the conversion
- `convert/documents.rs:635` (mara-src-11/f8): a title type that only a checked line can build
- `rules/consumer.rs:118` (mara-src-18/f4): a `PlannedEntry` that carries the relations it checked
- `rules/invariants.rs:154` (mara-src-19/f4): `Rows` typed by the planned outputs
- `session.rs:427` and `:436` (mara-src-21/f3): a store whose queue owns its outcomes

In `crates/mara-engine/src`:

- `authoring/relations.rs:306` (engine-src-01/f14): an item reference that a read-back document resolves
- `code.rs:191` (engine-src-02/f5): line starts that are never empty and begin at zero
- `code/outline.rs:303` and `:471` (engine-src-03/f3, rest): the same line starts, and a comment that carries the index of its run
- `document/region.rs:512`, `:558`, `:598` and `:783` (engine-src-06/f4, rest): a reader state that holds an open block, and a non-empty slice of blocks
- `evaluation/explain.rs:274` (engine-src-09/f1): a path that only leads through premises
- `facts.rs:252` (engine-src-11/f3): an edge that holds its target MID
- `fix.rs:415` and `:560` (engine-src-12/f3): a checked heading title, and a definition that carries its users
- `program/parser.rs:931` (engine-src-14/f10, rest) and `program/resolve.rs:1150` (engine-src-15/f7): an aggregate body parsed as one conjunction
- `program/resolve.rs:1123` (engine-src-15/f6): a record kind that holds its fields
- `snapshot/spelling.rs:36` (engine-src-23/f3): an enum of one or two edits
- `snapshot/spelling.rs:112` (engine-src-23/f4): a word index that only its own vocabulary makes
- `validation/checks.rs:444` and `:475` (engine-src-24/f4): an edge that holds its relation declaration
- `write.rs:318` (engine-src-25/f3): a non-empty list of rows
- `write/read_back.rs:957` (engine-src-26/f7): a splice range whose start is not past its end

Checked: each guard was found at its line. That its state cannot occur is the finding of the audit and of the two pull requests, and was not proved again.

- [ ] Get the maintainer's decision for each type
- [ ] File an issue for each type to add

## Reasons for Cancelling

The maintainer decided on 2026-12-29 against redesigning the types in Rust. The guards are harmless, and Blood is meant to replace that code.
