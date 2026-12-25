---
title: Hold each repeated rule of the engine's program, code and config modules once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T20:38:30Z
closed_at: 2026-12-25T20:49:25Z
---

## Goal

The program, code, config and pattern modules of `mara-engine` hold each repeated rule and helper once. The engine accepts, refuses, derives and prints exactly what it did before.

## Context

Unit `merge:mara-engine-src-program` of the slop audit lists 22 duplicates in 14 files of `crates/mara-engine/src`. Seven are in the parser of the program language, where a message, a line or a column of a refusal is behavior.

Mara items: REQ-PROJECT-AUTHORED-LOGIC, REQ-CODE-MARKER-LINKS, REQ-TEST-DECLARATIONS. None changes.

## Tasks

- [x] Merge the duplicates
- [x] Compare the old and the new engine on generated inputs and on what `mara` prints
- [x] Break each shared function and name the test that fails
- [x] Pass the steps of `pnpm run checks`

## Summary of Changes

All 22 findings are merged. No pair differed on any compared input, so no behavior had to win.

- Parser: `Parser::list` reads the fields of a record type, the attributes of a relation, the order of a plan, arguments and record values. `Parser::args` alone checks its `(`. `Parser::items` has one refusal of a misplaced doc comment.
- Lexer: `Lexer::push` adds every token. `pattern::char_length`, the older helper, gives the width of a character.
- Resolver: `Resolver::scoped` walks the namespaces for types and relations. `kinds` starts with `symbol` and `number`. `atom_names` uses `atoms_of_terms` and `atoms_of_expr`.
- Configuration: `paths` reads a required list of paths, and `toml_file::integer` an integer. `[rules]` missing beside entries is found with one scan.
- Shared: `diagnostic::line_starts` serves TOML files and programs. `outline.rs` and `node.rs` have other rules for line starts and keep their own.
- Code: `longest_prefix` and `outside` serve both callers each.
- Tests: `explain_one` and `refused_for_depth` replace three copies, and `owners` uses the scanned line count.

Proof:

- A scratch program linked the engine of `764ce4ff` and of this change and compared the full results, messages, lines and columns included, on 2,633,571 inputs. None differs and none panics. They hold every list of up to 6 pieces in 8 places of the grammar, every file of up to 4 items, every place where `(` must follow a name, characters of each UTF-8 width, invalid bytes, nesting from 0 to 110 levels, 150 and 5,000, and 400,000 random component scopes. They also hold the repository's 254 rule files cut short and edited at random, and configurations, schemas, markers, outlines and patterns. The program refuses two identical engines.
- `project validate`, `schema validate`, `query list` and `query report` in both formats print the same bytes and exit with the same status with both debug builds: 2,338 comparisons in 167 disposable projects, 166 of them with a changed or broken configuration, schema or rule file. The script refuses two identical binaries.
- 27 breaks, at least one in each shared function, each failed a named engine test. Nine of them passed all engine tests at first, so the engine gained two tests, `lists_take_a_comma_only_between_elements` and `excluded_nodes_hide_tests_and_namespaces_hide_modules`, and more cases in three others. The new cases also pass on the old code.
- `pnpm run checks:fast` passes with 1,072 nextest cases, the 1,070 of the base and the two new ones, and the same 248 Vitest cases. `mara-engine:build:wasm32`, `mara-wasm:lint:wasm32` and `mara:test:performance` pass. `verification-changes` and `test-changes` return only `complete`.

Known defects in the edited code keep their behavior: token offsets wrap at 4 GiB, a misplaced `.include` or `.override` gets a misleading message, and an unterminated block doc comment is refused for its place.

Ruled out: the shared list for the arguments of `min` and `max`, because the first one is read before the parser knows whether it is a call.
