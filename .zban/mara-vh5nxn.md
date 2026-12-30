---
title: Report a directory entry of unknown type in Blood
status: todo
type: bug
tags:
  - slop-audit
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-4tzzhg
discovered_from: mara-kxayvj
created_at: 2026-12-26T09:32:34Z
---

Finding `mara-src-22/f10` of the slop audit. It was implemented and reviewed in pull request 418, then taken out because it changes what a user sees and no Mara item or page sentence settles it.

## The defect on main

`list` in `crates/mara/src/tracked.rs` gives an entry the kind of a socket (`Kind::Other`) when `file_type()` fails. The walk in `crates/mara/src/inputs.rs` skips such an entry without a diagnostic when documents or code could only lie below it. Every document below it is then missing without a word. Linux asks for the type separately only where the file system does not give it with the name, so this needs such a file system and a failing lookup.

Shown with a temporary switch that made the type of `docs/closed` fail with EIO:

- Before, on `main`: `project validate` does not mention `docs/closed`.
- After, with the implementation: `docs/closed:1: error[io-error]: cannot tell whether docs/closed is a directory or a file, so Mara reads nothing there: Input/output error (os error 5)`.

`docs/engine.mara.md` names a directory that cannot be listed or examined, an input that cannot be read and a name that is not UTF-8. It does not name an entry of unknown type.

## The implementation

Commit `c7605da3` holds it, with its tests, in `tracked.rs`, `inputs.rs` and `inputs/admit.rs`. If the branch is gone, `git fetch origin pull/418/head` brings it back. A listing tells an unknown type (`Kind::Unknown`) from a known socket, pipe or device. Each request looks an unknown entry up again where an input could be and reports `io-error` when that fails. 242 runs of `project validate` and `item list` gave the same output, exit status and work counts as `main`.

No test can make the type fail through input. The test of the walk puts the entry into a kept listing through a `cfg(test)` helper.

## The disputed case

Documents `**/*.mara.md`, code `src/*` and `src/*/README.mara.md`, and an entry `src/notes.mara.md` of unknown type.

- With the implementation its diagnostic counts as missing code, because a code pattern can continue below it. `item rename` and `item delete` of unrelated items are then refused. `main` reports the entry and allows them.
- Two reviewers: this is a wrong refusal. The entry and its only possible match below are documents, so no code can be missing, and an operation that worked now fails.
- The author: the entry may be a directory. For a directory that it cannot examine, `main` asks the same question and refuses the rename with the same patterns, as a run of its build showed. The patterns cannot tell that every match below would be a document.

## Options

1. Take the implementation as it is. Mara refuses an edit when it cannot rule out missing code.
2. Take it, but never count an entry whose name makes it a document, a program or a temporary file as missing code. This keeps the result of `main` for such names, and misses code below a directory of such a name.
3. Leave `main` as it is, and accept that an entry of unknown type is skipped without a diagnostic.

Recommendation: option 1, with a sentence in `docs/engine.mara.md` that names an entry of unknown type. It is the only option that never lets an edit miss code, and the case that it refuses needs a failing lookup and unusual patterns.

- [x] The maintainer chooses an option.

## Decision of 2026-12-29

The maintainer approved the recommended option for the Blood version alone. Rust stays unchanged. ADR-PORT-APPROVED-DIFFERENCES records it. It is built with mara-4tzzhg. docs/engine.mara.md names such an entry then.

- [ ] Build it in Blood, with a controlled failure of the lookup as the test.
