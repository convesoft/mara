---
title: Show that a broken data-preserving write fails its linked test
status: done
type: task
discovered_from: mara-kf2tkp
created_at: 2026-12-24T10:21:39Z
closed_at: 2026-12-24T10:48:06Z
---

Goal: evidence that one consequential promise is protected by a test that fails when the behavior breaks, as `govern-verification` asks at adoption.

Context: mara-kf2tkp confirmed that every accepted requirement has a linked check. It did not show that any linked check catches a faulty implementation.

- [x] Choose an accepted requirement about a write that preserves user data on failure, and trace it from the entry point to the bytes on disk
- [x] In an isolated copy, remove the guard and confirm that the intended assertion of the linked test fails
- [x] Restore the guard and confirm both directions: the valid write succeeds and the invalid one is refused with the file unchanged
- [x] Record the requirement, the faulty control and the results here; file a bug if the linked test stays green

## Summary of Changes

The linked test catches the removed guard, so no bug was filed. No production code or test changed.

**Requirement.** `REQ-REFUSED-EDIT-CHANGES-NOTHING` (Accepted): a refused edit leaves every file byte-identical, and Mara refuses an edit when it finds, before its first write, that a file it would write changed after its snapshot.

**Path to disk.** `mara item create` and the other single-file edits go through `Batch::apply` (`crates/mara/src/cli/author/session.rs:199`), `Inputs::apply` (`crates/mara/src/inputs.rs:688`) and `write::apply` (`crates/mara/src/write.rs:248`). `write::apply` checks every target (line 274). `Target::replace` then writes a temporary file (line 415), checks the target again (line 424) and renames the file into place (line 425).

**Guard.** `self.check(&basis, work).map_err(removed)?;` at `crates/mara/src/write.rs:424`, the last check before the rename.

**Test.** `pauses::refuses_an_edit_whose_file_changed_at_either_pause` in `crates/mara/tests/authoring/pauses.rs`, marked `verifies` for the requirement.

**Faulty control.** Deleted only line 424 in a scratch worktree of 7c5f97e with its own target directory. The test failed at the intended refusal assertion (`pauses.rs:145`), at the second pause of the first case, `item create` into an existing document:

    assertion `left == right` failed: ["item", "create", "requirement", "docs/a.mara.md", ...] at 1
      left: Null
     right: "changed-file"

The run it printed had status 0: the edit succeeded instead of being refused. The panic stops the test before its assertion on the file's contents (`pauses.rs:152`). A scratch script covered that effect with the same binary: it changed the file at the second pause of an `item update`, and the update exited 0 and overwrote the other program's text.

| Source | Command | Result |
| --- | --- | --- |
| Scratch, unmodified | `cargo nextest run -p mara --test authoring refuses_an_edit_whose_file_changed_at_either_pause` | 1 passed |
| Scratch, guard removed | The same | 1 failed, as above |
| Scratch, guard restored (no diff to 7c5f97e) | The same | 1 passed |
| Branch checkout | `cargo nextest run -p mara --test authoring` | 32 passed |

**Both directions.** With the guard in place, in the scratch copy and in the branch checkout, the script's valid `item update` exited 0 and its body was on disk. The stale one exited 1 with `changed-file`, and `cmp` found the file identical to the other program's version.

**Unproven.**

- The first check (`write.rs:274`) was not removed on its own. For one file, the second check may hide its loss. For several files, it is what refuses the edit before the first rename.
- The faulty run stopped at its first failing case, so the other five operations were not shown to fail separately.
- A save by another program between the second check and the rename can still be lost, as the write procedure documents.
- Concurrent Mara writers (`REQ-WRITERS-SERIALIZED`), interrupted multi-file edits, power loss and platforms other than Linux were not exercised.
- The other tests linked to this requirement had no faulty control.
