---
title: Read grammar modules with slice splits
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:46:19Z
closed_at: 2026-12-25T19:09:24Z
---

Goal: the code that reads a grammar module splits its bytes in one way throughout, and accepts and refuses exactly the modules it does today.

`Reader::byte` and `Reader::take` in `crates/mara/src/grammar/module.rs` check bounds, split the slice and store the rest by hand. The standard library's `split_off_first` and `split_off` do the same on the reader's slice. This is unit X14 of the slop audit, finding mara-src-14/f7. No Mara item covers the file by grounding.

These bytes are downloaded, so the reader is input validation. A module that ends too early must stay refused with `its module cannot be read`, without a panic.

- [x] Cover both reads with truncated modules, and pass on the old code.
- [x] Replace the bodies of `byte` and `take`.
- [x] Compare tests and markers with the base, and run `checks:fast`.

## Summary of Changes

`Reader::byte` is now `self.0.split_off_first().copied()` and `Reader::take` is `self.0.split_off(..length)`. Nothing else in the reader changed.

What each read does with too little input, before and after:

| Read | Before | After |
| --- | --- | --- |
| `byte` on an empty slice | `split_first` gives `None`, the slice stays | `split_off_first` gives `None`, the slice stays |
| `take` past the end | the length check gives `None`, the slice stays | `split_off` gives `None`, the slice stays |

In both versions `language` turns that `None` into `its module cannot be read`.

`takes_a_grammar_and_refuses_other_modules` covered only a last section cut short, and no exact error. It now has five more truncated modules that check the error text: two for `take` (a section and a name past the end) and three for `byte` (no size, no count, no index).

Proof:

- The new cases pass on the old code and on the new code.
- A scratch program compared both versions of the reader. They agree on 1,485 direct reads, with lengths up to `usize::MAX`, in the result and in the bytes left. `language` returns the same result for every prefix of the Rust and Bash fixture grammars, 2,476,325 in all.
- `pnpm run checks:fast` passes with the counts of the base bbad3f57: 779 `mara` and 287 other nextest cases, and 236 Vitest cases in `mara-npm`.
- `verification-changes` and `test-changes` give only their `complete` row, with 1,263 tests on both sides. No marker is lost or moved.

No approach was ruled out. No Mara item changed.
