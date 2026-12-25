---
title: "project convert replaces the MID of an item whose :mid: line has no space after the colon"
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-wjy3sh
  - mara-gsdycs
created_at: 2026-12-25T15:41:52Z
---

0.3.0 read `:mid:01M1…` without a space after the second colon. `project convert` does not take such a line as metadata. The item gets a new MID, the report says it had none, and links by the old MID stop working. The old line ends up as text in the body, and so does every metadata line after it.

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
:title: A
:status: draft
:mid:01M1PXP2KGFTACAY742WPSWRK7

Body.
:::
E
mara --no-daemon project convert    # exit 0
```

```text
a.mara.md:3: item `REQ-A` has no MID: it gets the MID `01MAPXNWXQ4YADCNVZV555GZ09`, which a rerun gives it again
```

The converted item has the new anchor, and `:mid:01M1PXP2KGFTACAY742WPSWRK7` is the first line of its body. A mention `[[01M1PXP2KGFTACAY742WPSWRK7]]` stays as text, with the report entry `names no item, so it stays as text`.

Cause: `meta` at `crates/mara/src/convert/scan.rs:173` returns nothing for a value that does not start with a space or a tab, which also ends the metadata of the block. 0.3.0 split at the second colon and trimmed the value (`v0.3.0:src/corpus/markdown.rs:747-776`).

See REQ-CONVERT-DIRECTIVE-CORPUS in [migration](../docs/migration.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`. The mention by the old MID was run only by the second check of the audit.

- [ ] A metadata line without a space after the second colon converts as 0.3.0 read it, for `:mid:`, `:title:`, fields and relations
- [ ] A test covers a mention by the MID of such an item
