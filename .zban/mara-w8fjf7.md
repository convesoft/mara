---
title: Check the Rust and Blood rule parsers against one set of answers
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-d1mmj9
created_at: 2026-12-28T20:31:18Z
---

The Blood tests hold answers recorded from Rust at mara-d1mmj9. A later change to the Rust grammar would leave them green while the two parsers disagree.

Commit one file of about 200 rule texts with their expected trees and refusals. A Rust unit test and a Blood test each check against it. The Rust side needs a tree printer for tests only.

Mara items: ADR-PROGRAM-PROFILE, ADR-PORT-RULE-TREE, ADR-PORT-BASELINE.

- [ ] Take the inputs from the comparison of mara-d1mmj9 so that each production and each refusal occurs.
- [ ] Show that one changed production in either parser fails its own test. Run dev checks and the Blood checks in a disposable copy.
