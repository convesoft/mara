# Write safety

## Write procedure

After a failed edit, inspect the list of replaced files. If the list is empty, reread the target before retrying. Otherwise follow the recovery column, run `mara project fix`, and run `mara project validate`. Use the MID to locate a renamed item.

| Operation | Order | Rerunning an interrupted operation |
| --- | --- | --- |
| Move | Destination file, then removal from the source file, then inbound link paths | Works while the item is in both files: the move skips the first step when the destination already holds the item as the move would write it, wherever in that file |
| Rename | Code markers that name the old ID and the text of mentions whose text is the old ID, then the item's `ID` row, then the text of inbound relation links ([ADR-MENTIONS-BEFORE-ID-ROW](#01M7FAG325QB1J18HQQQFMBJDS)) | Works while the old ID still resolves; after the `ID` row only stale relation link text is left |
| Fix | Each changed document in path order ([Fix repairs](index.mara.md#fix-repairs)) | Works: each document's repairs depend on no other document |
| Conversion | The report file, each changed document in path order, the schema, the configuration last ([Conversion mapping](../migration.mara.md#conversion-mapping)) | Works: until the configuration is written the project is a 0.3.0 project, which a rerun completes ([ADR-CONVERSION-RERUN](../migration.mara.md#01M7F9N0J8E9GJPCEATS4MQX7T)) |

- A file is written once, with every change the edit makes to it, at the first step that changes it, other files of one step in path order. A rename writes the item's file at the `ID` row step, after every other file with mention text.

1. Mara serializes writers with an advisory lock on `.mara`. A new project creates that directory first.
2. Before writing, Mara checks every target against its original hash. New files must still be absent.
3. Mara writes a hidden temporary file in the same directory, preserves permissions, flushes it, checks the target again, renames the file, and flushes the directory.
4. Hosts that retain state refresh the changed inputs before serving the next request.

A changed target gives `changed-file`, a symbolic link on a write path gives `symbolic-link`, and a failed read or write gives `io-error`. A failure after a rename lists the files already replaced. If cleanup fails, the diagnostic names the temporary file.

The lock binds only Mara. A concurrent save after the last check can be lost. Replacing a directory during the edit can redirect a rename or leave a temporary file behind.

## Requirements

---

<a id="01M7BF6HHH01T5XJNAF7DM433R"></a>

### A write touches only what it must

| Type | Requirement |
| --- | --- |
| ID | REQ-MINIMAL-REWRITE |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A write changes only the spans its operation requires. All other bytes, including the author's Markdown formatting and line endings, and the file's permissions are preserved.

---

<a id="01M7BF6HHTMM6D6QAF0BHFBCE6"></a>

### A refused edit changes nothing

| Type | Requirement |
| --- | --- |
| ID | REQ-REFUSED-EDIT-CHANGES-NOTHING |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

An edit that Mara refuses leaves every file byte-identical. Mara refuses an edit when it finds, before its first write, that a file it would write changed after the snapshot the edit was computed against.

---

<a id="01M7BF6HJ3758Y06V61901ZSKK"></a>

### An interrupted edit loses nothing

| Type | Requirement |
| --- | --- |
| ID | REQ-INTERRUPTED-EDIT-LOSES-NOTHING |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

An edit interrupted between files, or stopped because a file changed after its first write, never loses an item. It leaves at worst a duplicate item, stale link paths, stale link text, code markers whose ID does not resolve yet, or a 0.3.0 project that rerunning the conversion completes, each reported as a diagnostic.

---

<a id="01M7CXC2N8EZYVHGY7T2GPPB3X"></a>

### Mara's writers never overwrite each other

| Type | Requirement |
| --- | --- |
| ID | REQ-WRITERS-SERIALIZED |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

When two Mara processes edit the same project at the same time, neither edit is lost: the second one is computed after the first, or is refused.

---

## Decisions

---

<a id="01M7FAG31QX231C198D72N3FN9"></a>

### Re-derive after a write only in a host that keeps state

| Type | Decision |
| --- | --- |
| ID | ADR-NO-REDERIVATION-IN-CLI |
| Status | Accepted |
| Justifies | [REQ-WORK-FOLLOWS-CHANGE](../performance.mara.md#01M7BF6H3A6YQ43351V9YSV3SQ) |

- Refresh changed inputs after a write only in hosts that keep state between requests.
- Rebuilding a snapshot before the direct CLI exits cannot serve another request.

---

<a id="01M7FGKVAQ87E074MAY6594DB3"></a>

### Check a write's paths as they are when it uses them

| Type | Decision |
| --- | --- |
| ID | ADR-WRITE-PATHS-AS-USED |
| Status | Accepted |
| Justifies | [REQ-REFUSED-EDIT-CHANGES-NOTHING](#01M7BF6HHTMM6D6QAF0BHFBCE6) |

- Check each path for symbolic links when used. Require stable parent directories during a write.
- Holding every directory open would add platform-specific machinery and still leave concurrent edits outside Mara's lock.

---

<a id="01M7FAG325QB1J18HQQQFMBJDS"></a>

### Rewrite mention text before the `ID` row

| Type | Decision |
| --- | --- |
| ID | ADR-MENTIONS-BEFORE-ID-ROW |
| Status | Accepted |
| Justifies | [REQ-INTERRUPTED-EDIT-LOSES-NOTHING](#01M7BF6HJ3758Y06V61901ZSKK) |

- **Decision** A rename rewrites code markers and mention text, then the `ID` row, then inbound relation link text. A rename stopped before the `ID` row is completed by a rerun; one stopped after it leaves only stale relation link text, which validation reports and fix rewrites.
- **Rejected** Mention text after the `ID` row, with the relation link text. A stop after the `ID` row would leave mentions with the old ID that no diagnostic reports, since mention text is free, and that no rerun reaches.

---

<a id="01M7FCGJEWJ4EG946TYEVJAMW1"></a>

### Test the write procedure's checks through pause points in debug builds

| Type | Decision |
| --- | --- |
| ID | ADR-DEBUG-PAUSE-POINT |
| Status | Accepted |
| Justifies | [REQ-REFUSED-EDIT-CHANGES-NOTHING](#01M7BF6HHTMM6D6QAF0BHFBCE6) |
| Enforcement | Structural |

- Compile pause points only into debug builds. Tests can change a file between the two checks and interrupt a write at a known step.
- Timing a concurrent edit cannot reliably stop the real CLI at a specific check.

---

<a id="01MAYBZGPH8F7MAD31V8AQY83Q"></a>

### Model the write procedure in TLA+

| Type | Decision |
| --- | --- |
| ID | ADR-WRITE-MODEL |
| Status | Accepted |
| Justifies | [REQ-INTERRUPTED-EDIT-LOSES-NOTHING](#01M7BF6HJ3758Y06V61901ZSKK) |
| Justifies | [REQ-WRITERS-SERIALIZED](#01M7CXC2N8EZYVHGY7T2GPPB3X) |

- **Decision** Check the order of the [write procedure](#write-procedure) with TLC, over two writers, an outside save and a stop at every step. The tests stop a writer at chosen steps and cannot try every order. `dev verify writes` runs it.
- **Decision** Keep the tests as the proof of the code. The model shows that the procedure is right, not that an implementation follows it.
- Reconsider it when a write takes other steps, such as a journal, or when a writer no longer holds the lock from its load to its end.

---

<a id="01M7BF6GW5PH28XAS4VF6EJF8G"></a>

### Order multi-file writes instead of journaling them

| Type | Decision |
| --- | --- |
| ID | ADR-NO-MUTATION-JOURNAL |
| Status | Accepted |
| Justifies | [REQ-INTERRUPTED-EDIT-LOSES-NOTHING](#01M7BF6HJ3758Y06V61901ZSKK) |

- **Decision** Check every target before the first write, then order the writes so that an interruption leaves only states validation reports. The MID in each link fragment keeps identity intact meanwhile, and one write lock per project serializes Mara's writers.
- **Rejected** A journal of preimages with an explicit rollback command, as in 0.3.0. It adds transaction state that blocks writers, and recovery code.
- **Rejected** Fix removing one copy after an interrupted move. Fix would delete an item and guess between the copies.
