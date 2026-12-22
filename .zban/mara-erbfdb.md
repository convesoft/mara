---
title: Match Vitest results to the tests that verify a contract
status: in-progress
type: feature
parent: mara-nz4zdy
blocked_by:
  - mara-wn2prp
discovered_from: mara-m07j1y
created_at: 2026-12-22T16:37:01Z
---

Extend docs/results.mara.md to Vitest, the next runner the maintainer uses. Its JUnit report can name the file (`addFileAttribute`) but gives no line.

- [ ] Add JavaScript and TypeScript grammars to the catalog and a test query for `describe`, `test`, `it`, their modifiers and `.each`
- [ ] Give a marked test call an owning declaration, because the upstream `tags.scm` has none for it
- [ ] Add a Vitest reporter profile and match parameterized titles without guessing
- [ ] Match parameterized Rust tests such as `#[rstest]` the same way. nextest reports one case for each set of values
- [ ] Run it end to end on the Vitest tests of `packages/mara-npm`
- [ ] Use the queries of Neotest and Zed as references. The Jest query of Neotest missed `test.skip`, and the one of Zed missed a title in backticks
