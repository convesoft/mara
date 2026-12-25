---
title: "project convert drops a trailing # from a Setext heading"
status: todo
type: bug
tags:
  - slop-audit
discovered_from: mara-5kc1t3
created_at: 2026-12-25T16:34:34Z
---

0.3.0 items could hold a Setext heading, a line underlined with `---` or `===`. `project convert` writes it as a heading with `#` in front. When the heading's text ends with ` #`, the converted heading loses that `#`: Markdown reads trailing hashes in such a heading as a closing mark, not as text. The conversion exits 0, the report does not name the heading and the project is valid.

Save this as `setup.sh` in an empty directory. It makes a 0.3.0 project.

```sh
mkdir -p .mara docs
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
relations: {}
E
cat > docs/a.mara.md <<'E'
:::mara requirement REQ-A
:mid: 01M7FX0D000000000000000001
:title: Item REQ-A
:status: draft

Body.

Ends with #
-----------

More.
:::
E
```

```sh
sh setup.sh
mara --no-daemon project convert     # exit 0
grep 'Ends with' docs/a.mara.md
mara --no-daemon project validate    # valid
```

Observed:

```text
## Ends with #
```

Its text is `Ends with`. Expected, with the text `Ends with #` that the input has:

```text
## Ends with \#
```

Cause: `crates/mara/src/convert/documents.rs` joins the marker and the heading's text with `format!` where it converts a Setext heading (line 448 at `11355cbd`). It does not escape trailing hashes. `write::heading` in `crates/mara-engine/src/write.rs` does, for the titles that Mara writes. It also refuses a title that is empty after trimming or that holds a carriage return, so the conversion cannot call it without handling those two cases.

See REQ-CONVERT-DIRECTIVE-CORPUS in [migration](../docs/migration.mara.md).

Checked: reproduced with `mara` 0.4.1-rc.3 in a disposable project. The issue that this one was discovered from edits the same file and leaves this behavior as it is.

- [ ] A converted Setext heading keeps the trailing hashes of its text
- [ ] A test covers a Setext heading whose text ends with ` #`
