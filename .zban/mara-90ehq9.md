---
title: Validate grammar catalog entries and the pins they produce consistently
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
  - audit
related:
  - mara-d41wg3
  - mara-54em6a
discovered_from: mara-779tms
created_at: 2026-11-21T21:32:43Z
---

Goal: what `mara code add` accepts from its catalog and what it checks after writing the pin are the checks the configuration itself applies, and the tests read the catalog with the real parser.

Context: found by the architecture audit after 0.4.0-alpha.5 (Gemini, at `368fad1`, 2026-11-21); wave: seam. Locations are as of that commit. Exotic today: only the shipped catalog and the debug-only override reach the first point, and the second needs a write that damages `[rules]`.
- `catalog::check` (`crates/mara/src/cli/code/catalog.rs`, near 45–106) checks names, versions and URLs through `mara_engine::config`, but for `comment_prefixes` only that the list is not empty; `config::prefixes` (`crates/mara-engine/src/config.rs`, near 350–380) also refuses an empty prefix, white space and duplicates. A catalog entry with such a prefix passes the catalog and fails later in `pin::read_back` as `unreadable-edit`.
- `pin::read_back` (`crates/mara/src/cli/code/pin.rs`, near 135–172) compares `[rules]` before and after the edit only by whether it exists, not by its contents (REQ-REFUSED-EDIT-CHANGES-NOTHING, the read-back guard of `docs/authoring/writes.mara.md#write-procedure`).
- `catalog.rs` is private to the binary crate, so `crates/mara/tests/code/add.rs` (near 508–555) parses `catalog.toml` by hand, twice, differently (the cause of mara-d41wg3).

- [ ] One exported check of comment prefixes serves the configuration and the catalog
- [ ] `pin::read_back` compares the rules table's contents, line numbers aside
- [ ] The catalog parser is reachable from the tests, and `add.rs` uses it

## mara-d41wg3

In both catalog tests, parse the shipped catalog and require Rust and Python. Compare full URLs and verify extensions and comment prefixes in an unconfigured project. Distinguish debug overrides from shipped cases.

- [ ] `the_built_in_catalog_pins_the_fixture_grammars` and the ignored real-repository test (`crates/mara/tests/code/add.rs`) name rust and python themselves, so dropping an entry fails them; both read the parsed catalog, not the TOML's text
- [ ] The URL check compares the whole expected URL, not that `/v<version>/` occurs somewhere in it
- [ ] A test adds each catalog language to a project that declares no language and checks the extensions and comment prefixes `code add` writes (the real-repository test's project declares both languages already, `crates/mara/tests/code/main.rs`)
- [ ] The test comments explain which cases use the debug catalog override: the loopback cases do, the fixture check reads the embedded catalog, and the real-repository case uses the shipped one

## mara-54em6a

Choose and test the diagnostic emitted for an invalid catalog URL before any connection.

- [ ] The code and `docs/code.mara.md#grammar-assets` agree on the diagnostic for an invalid catalog URL, with a test

See ADR-READ-BACK-EVERY-EDIT, REQ-ONLY-CODE-ADD-DOWNLOADS.
