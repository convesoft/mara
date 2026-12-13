---
title: A. Test parser and template behavior independently of the checkout
status: in-progress
type: task
parent: mara-nr89es
created_at: 2026-12-13T16:52:55Z
---

A documentation edit must leave the fixture tests independent. Keep repository validation in `mara:validate`.

- [ ] Branch from the plan on trunk. Own `crates/docs-checks/`, the two stale docs-checks comments in `crates/mara/tests/init.rs`, `ADR-NX-RUST-TASKS` and `VER-PROJECT-INIT` on their current pages.
- [ ] At Decide, preserve REQ-SOURCE-IS-PUBLISHED-FORM, REQ-SCHEMA-INSPECTION and REQ-PROJECT-INIT. Update the cache and proof claims. Keep the existing docs-checks target.
- [ ] Replace directory walks, Markdown table reads and DES fence extraction with small owned fixtures. Cover anchor recognition outside fences, line endings, links, spans, invalid inputs, config and schema loading, rule consumers, code language settings and the public fact format. Exercise the shipped engineering and empty files directly. C extends the same template cases to lean.
- [ ] Remove the repository docs and project globs from the test inputs. Keep templates and TMPDIR. Leave the validator's inputs intact.
- [ ] **Unit** Run `pnpm nx run docs-checks:test --skip-nx-cache`. Record passing cases for line endings, fenced anchors, invalid configurations and distinct built-in schemas. A malformed fixture must fail the intended assertion.
- [ ] **Live** In a disposable copy of the committed tree omitting root `docs/` and `.mara/`, install with the frozen lockfile and repeat the uncached target. Expect exit 0. Check `pnpm nx show project docs-checks --json` and the normal checkout's `pnpm nx run mara:validate` to confirm separate coverage.
- [ ] **Perf** Compare the resolved inputs on trunk and head. Require zero root docs or project globs in docs-checks and zero missing template globs. Record the epic's CPU gate at or below 2.3×.
