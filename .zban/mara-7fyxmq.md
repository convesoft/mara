---
title: An interrupted project fix can leave a link to a MID that no item gets
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-pvqpse
created_at: 2026-12-25T15:41:51Z
---

`project fix` gives new MIDs to items and writes links to them, one file at a time. When it stops after a file that links to an item in a later file, a rerun gives that item a different MID. The link in the first file then points to nothing, and no later fix repairs it. The user must rewrite the link by hand. No item is lost, and the link text still holds the ID.

```sh
mara --no-daemon project init --template lean
mkdir -p docs/d
printf '## A\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-A |\n| Status | Draft |\n| Derives from | REQ-D |\n\nx\n' > docs/a.mara.md
printf '## D\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-D |\n| Status | Draft |\n\nx\n' > docs/d/d.mara.md
cp docs/d/d.mara.md d.orig
mara --no-daemon project fix
cp d.orig docs/d/d.mara.md    # the state that a stop after docs/a.mara.md leaves
mara --no-daemon project fix
mara --no-daemon project validate
mara --no-daemon project fix
```

```text
docs/a.mara.md:9: error[broken-link]: no item has MID 01MAPXNBXKMEDJ2A93KJR8QDGQ, the target of this relation
invalid: 1 error, 0 warnings
nothing to fix; `mara project validate` reports what is left
```

The stop is simulated by restoring the second file. The writer renames the files into place one by one in path order (`crates/mara/src/write.rs:279-286`), so a real stop leaves the same files.

Cause: the planner draws a random MID on every run (`crates/mara-engine/src/fix.rs:215-225`), and the repair of relations skips a link whose MID no item has (`crates/mara-engine/src/fix.rs:464-466`). The repair of the bare ID that writes such a link is at `:453`.

REQ-INTERRUPTED-EDIT-LOSES-NOTHING in [the write procedure](../docs/authoring/writes.mara.md) lists what an interrupted edit may leave. A link to a MID that no item has is not in that list.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] After a stop at any file, rerunning `project fix` leaves a project without a broken link
- [ ] The interruption cases of `crates/mara/tests/fix.rs` cover a link to an item in a later file that has no anchor yet
