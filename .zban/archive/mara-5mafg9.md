---
title: One Markdown link parser, and one write path for relink and fix
status: done
type: task
parent: mara-qzp1gd
created_at: 2026-11-20T20:22:51Z
closed_at: 2026-12-14T11:38:18Z
---

Goal: links are found by one parser, and the operations that rewrite links write through one path with one read-back rule.

Context: Found by the maintainer's code audit of 2026-11-20 (at `a5f8ec0`, then `a5f8ec0..c6a9706`), filed at the maintainer's request. Locations were checked at `c6a9706`. Items: `docs/authoring/writes.mara.md#write-procedure` and the items for `project fix` and for `item move` / `item rename` in docs/authoring/. Data safety: every write stays checked before it replaces a file (REQ-INTERRUPTED-EDIT-LOSES-NOTHING); this issue changes structure, not behaviour, and any difference in what the two parsers accept today is a finding to report, not to decide silently.

- [x] `crates/mara-engine/src/fix.rs` and `crates/mara-engine/src/relink/links.rs` each parse Markdown links and can drift apart. One shared parser; list every input on which the two disagree today and say which result is kept and why
- [x] `crates/mara-engine/src/relink.rs`, `crates/mara/src/cli/author.rs` and `crates/mara/src/cli/fix.rs`: `relink` and `fix` handle the read-back differently and repeat the CLI's write-session scaffolding. One write-session path with one read-back rule

Done when both are done, the existing tests for fix, move and rename pass unchanged or their changes are listed with the reason, and the local checks pass.

See REQ-ONE-FIX-OPERATION, REQ-MOVE-ITEM, REQ-RENAME-ID.

## Decisions made

- Share one destination parser with explicit fix and relink rules (ADR-LINK-DESTINATION-SPELLING). A shared acceptance rule would change which repairs run or which moves succeed.
- Use one locked session and prepare the entire batch before applying it (ADR-READ-BACK-EVERY-EDIT). Reuse the checked single-file result, read splices back against the original snapshot, and keep the code marker check in rename planning. Keep each command's diagnostics, file order, and checks for existing and absent files.

## Parser comparison

Compared the original locators at 96c7c3d on spans and destinations from the document parser. Among 33,798 resolved references, only move matched 5,839 inline paths and 2,538 definitions, only fix matched 906 definitions, and both selected different inline ranges 504 times. M below stands for a real MID.

- Inline or reference paths with backslash escapes of ASCII punctuation, such as `a\.md#M`, match move after unescaping. Fix leaves them for validation because its match must be literal. Both skip character references such as `a&amp;b#M` unless another candidate matches. A move refuses a required rewrite when there is no match.
- Fix needs exactly one literal destination after `](`, optional horizontal space and at most one line ending, with optional angle brackets. Whitespace or the final closing parenthesis must follow. A lookalike in code in the label or in a title such as `"](a#M )"` can make the match ambiguous. It can also be the only literal match when the destination uses escapes. Move takes the last matching path before a literal fragment, including in `"(a#M)"`, `"see a#M here"` or `"see <a#M>"`. The deferred title bug stays with mara-j30pfj.
- For definitions, fix starts at the first opening bracket, rejects unescaped nested brackets, and treats backticks as text. Move starts at byte zero and skips nested brackets and code spans. A backtick in the label paired with one in the title can hide the close from move. Indentation differs on raw slices only because the document parser starts the span at the bracket.
- After the colon, fix allows horizontal space and one line ending. Move trims all leading whitespace, so a nonbreaking space that belongs to the path can prevent a match. Move reads up to the first closing angle bracket or ASCII whitespace and requires no separator after the closing angle bracket. Fix requires the literal destination followed by the end or Markdown whitespace. Keep these boundaries to preserve existing refusals on unusual input.
- On raw, partial inline spans, move needs a preceding unescaped opening parenthesis or whitespace for a bare path, or an opening angle bracket for a bracketed path. It can match without a complete label, across extra blank lines, or before trailing text. Fix requires the final parenthesis. The host supplies complete parsed spans.

## Verification

- The shared parser returned each caller's baseline range or refusal on all 33,798 references. Additional checks covered raw spans, leading whitespace in angle brackets, and lookalikes in titles. Three new unit tests cover spelling and boundary differences.
- Ran the same 35 fix and relink CLI tests at base and head. All passed unchanged, including interruption and recovery at file boundaries. A disposable project produced identical JSON, write order, and file hashes after fix, move, rename, and a second fix.
- Both pnpm run checks:fast and pnpm run checks passed. The full run included the three new tests, Wasm checks and 32 release performance tests. No operation or work counter changed.
- Project fix found nothing to repair. Schema and project validation reported zero errors and warnings. Checked the enforcement map and enforcement links for the affected edits and write guarantees. All accepted obligations have proof. The sole unenforced requirement is the existing draft REQ-TIME-BUDGETS.
