---
name: verify-writes
description: "Check the order of Mara's write procedure with TLA+: the lock, the two checks, the renames and a stop at every step. Use it when a change touches `crates/mara/src/write.rs`, the order of the files of an edit, or a port of either."
disable-model-invocation: true
---

# Check the write procedure

**Property.** Two writers at once, an editor that ignores the lock and a stop at any step lose no item and no edit, and an edit that Mara refuses changes nothing.

**Harm.** A lost item is lost user data, in a file that looks normal. The tests stop a writer at chosen steps and cannot try every order.

TLA+ fits because the danger is in the order of steps, not in the data. [ADR-WRITE-MODEL](../../../docs/authoring/writes.mara.md#01MAYBZGPH8F7MAD31V8AQY83Q) records the choice.

## Run it

```sh
dev verify writes             # about 2 s
dev verify writes --traces    # also prints the counterexample of each rule
```

It needs `java` 11 or later on the `PATH`. The first run downloads TLC 1.7.4 and checks its SHA-256. It exits with 0 only when the procedure holds in all 828 states and TLC finds the expected failure without each of the four rules. It exits with 1 when one of these does not hold, and with 2 on a broken setup.

## What the model covers

The mapping of [Writes.tla](Writes.tla) was confirmed at commit `488c3240daaf0b684260dee74f3613bbea11c201`.

| Action | Code in `crates/mara/src/write.rs` | Rule |
| --- | --- | --- |
| `Take` | `WriteLock::take` | `Locks` |
| `Load` | The caller, which loads its inputs while it holds the lock | `Locks` |
| `CheckAll` | The first loop of `apply` | `ChecksAll` |
| `Recheck` | `Target::replace`, up to its last `check` | `Rechecks` |
| `Rename` | `Target::replace`, its `fs::rename`, in the order that the caller gave the files | `AddsFirst` |
| `Kill` | A stop at any step, which releases the lock | |
| `Save` | An editor outside Mara | |

| Invariant | Fails without | Requirement |
| --- | --- | --- |
| `ItemKept` | `AddsFirst` | REQ-INTERRUPTED-EDIT-LOSES-NOTHING |
| `EditsKept` | `Locks` | REQ-WRITERS-SERIALIZED |
| `EarlyChangeRefused` | `ChecksAll` | REQ-REFUSED-EDIT-CHANGES-NOTHING |
| `SaveKept` | `Rechecks` | The [write procedure](../../../docs/authoring/writes.mara.md#write-procedure) |

A pass covers one move and one edit of the same two files, one outside save and a stop of either writer. It assumes that a rename is atomic, that the system releases the lock of a stopped process, and that a check notices every change. It leaves out:

- An outside save between the last check of a file and its rename. Mara cannot notice it, and the write procedure says so.
- Temporary files, directories, symbolic links, file modes and `fsync`. The suites `authoring`, `relink` and `fix` test them.
- Edits of three or more files, and the order of a rename of an ID.
- Whether the code follows the model.

## Read a failure

Read every result with `/statechart`, on `Writes.tla` with a configuration that sets the four constants and names the four invariants. It prints the shortest path to the broken rule. The whole model has more states than it draws, so it draws only the failure.

Then replay the path against the code. The pause points of [ADR-DEBUG-PAUSE-POINT](../../../docs/authoring/writes.mara.md#01M7FCGJEWJ4EG946TYEVJAMW1) stop a real writer at a step.

- **The code can do these steps:** it is a bug in Mara. Report the steps and the harm. Do not weaken the invariant.
- **The code cannot do them:** the model drifted. Correct the action, and say in the commit which code it follows.
- **Only the number of states differs:** an action changed. Check it against the table, then change `STATES` in [check.mjs](check.mjs).

## After a change to the write procedure

1. Compare `git diff 488c3240daaf0b684260dee74f3613bbea11c201 -- crates/mara/src/write.rs` with the table, action by action.
2. For an intended change, edit the action first. Keep each invariant, unless its requirement changed.
3. For a new rule, add a constant to the model and to `RULES` and `BREAKS`, so that the check also proves that the rule is needed.
4. Remove each rule from the real code once, build `mara`, and run the suites that are the proof of the code:

   ```sh
   MARA_BIN=/path/to/the/broken/mara cargo nextest run --package mara --test authoring --test relink --test fix
   ```

   On 2026-12-28, at the commit above, 2 of the 84 tests failed or timed out without the lock, 2 without the first check, 8 without the last check and 7 with the order reversed.
5. Restore the code, run `dev verify writes`, and set the commit in this file to the one that you compared.

A port of Mara follows the same procedure: map its functions in a second column, and repeat step 4 with its executable.
