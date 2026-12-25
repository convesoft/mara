---
title: Rerunning an interrupted conversion can silently lose a relation between two files
status: todo
type: bug
priority: high
tags:
  - slop-audit
related:
  - mara-wjy3sh
created_at: 2026-12-25T15:41:51Z
---

When `project convert` stops between two documents and is run again, a relation can disappear. It happens when the document already converted stated the relation by its inverse name and the item that must hold the row is in a document not yet converted. The rerun exits 0, `project validate` says valid, and the conversion report does not mention the loss.

Save this as `setup.sh` in an empty directory. It makes a 0.3.0 project.

```sh
mkdir .mara
printf 'format_version = 3\n\n[project]\nname = "demo"\nschema = ".mara/schema.yaml"\n\n[content]\ninclude = ["**/*.mara.md"]\n' > .mara/project.toml
cat > .mara/schema.yaml <<'E'
format_version: 3
flavours:
  requirement:
    description: An obligation.
    use_when: [x]
    avoid_when: []
    distinguish_from: {}
    id_prefix: REQ-
    body: required
    fields:
      status: {type: enum, values: [draft]}
relations:
  depends_on:
    description: Needs.
    source: [requirement]
    target: [requirement]
    inverse: required_by
E
```

```sh
sh setup.sh
cat > a.mara.md <<'E'
# REQ-A

:::mara requirement REQ-A
:mid: 01M7FX0D000000000000000001
:title: Item REQ-A
:status: draft
:required_by: REQ-B

Body.
:::
E
cat > b.mara.md <<'E'
# REQ-B

:::mara requirement REQ-B
:mid: 01M7FX0E000000000000000001
:title: Item REQ-B
:status: draft

Body.
:::
E
cp -r . ../full && (cd ../full && mara --no-daemon project convert)
# The state that a stop after the first document leaves:
cp ../full/.mara/conversion-report.json .mara/
cp ../full/a.mara.md .
mara --no-daemon project convert    # exit 0
diff -r . ../full
```

```text
diff -r ./b.mara.md ../full/b.mara.md
12a13
> | Depends on | [REQ-A](a.mara.md#01M7FX0D000000000000000001) |
```

The stopped state is built by copying files, not by killing the process. The writer replaces the files one by one in the order report, documents by path, schema, configuration (`crates/mara/src/convert.rs:224-247`), so a real stop leaves the same files. Writing `[[required_by:REQ-B]]` in the body of REQ-A instead of the metadata line loses the same row.

Cause: a converted document has no `:::mara` blocks left. `resume_label_relations` at `crates/mara/src/convert/documents.rs:459` replays only the assertions inside link labels that the report recorded, so the others are gone. `crates/mara/tests/convert/stops.rs` misses it because the target of its only inverse assertion sorts before the source and is already written.

This breaks ADR-CONVERSION-RERUN, which says that no user data is lost, and the statement in [migration](../docs/migration.mara.md) that a rerun writes the files an uninterrupted run writes.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`. The second check of the audit also ran the variant with the assertion in the body, which was not run again.

- [ ] A rerun after a stop at any file gives the files of an uninterrupted run, for inverse assertions in metadata and in a body, whichever document sorts first
- [ ] `stops.rs` has a fixture whose inverse assertion is in the document that is written first
