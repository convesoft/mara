---
title: project convert silently skips documents below a directory whose name is not UTF-8
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-wjy3sh
  - mara-gsdycs
created_at: 2026-12-25T15:41:52Z
---

On Linux, `project convert` leaves out every document below a directory whose name is not valid UTF-8, and neither the output nor the report says so. The run exits 0 and the project counts as converted, so it cannot be converted again. Only a later `project validate` names the directory, and the skipped documents still hold their 0.3.0 blocks.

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

Body.
:::
E
d=$(printf 'bad\377dir'); mkdir "$d"
cat > "$d/b.mara.md" <<'E'
# REQ-B

:::mara requirement REQ-B
:mid: 01M7FX0E000000000000000001
:title: Item REQ-B
:status: draft

Body.
:::
E
mara --no-daemon project convert    # exit 0, no word of the directory
grep -c :::mara "$d/b.mara.md"
mara --no-daemon project validate    # exit 1
```

The `grep` prints `1`. The validation prints this, with the byte that is not UTF-8 replaced:

```text
bad?dir:1: error[io-error]: the name of bad?dir is not UTF-8, so Mara cannot read it: rename it
```

Cause: `crates/mara/src/convert/discover.rs:88` skips such a name with `else { continue }`. 0.3.0 read these documents, according to its code (`v0.3.0:src/corpus.rs:579` and `:607-611`). 0.3.0 itself was not run.

See REQ-CONVERT-DIRECTIVE-CORPUS in [migration](../docs/migration.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] The conversion refuses a directory whose name is not UTF-8 with a diagnostic that says to rename it, and writes nothing
- [ ] A test on Linux covers it

Pull request 419 (mara-3k07ma) made the conversion refuse. `refuses_a_document_below_a_directory_whose_name_is_not_utf8` in `crates/mara/tests/convert/mapping.rs` covers it on Linux. With the project of this issue, `project convert` now ends with an `io-error` and exit status 1. Checked with a build of `9c3a8261`, whose code is that of `main` at `ac3da879`.

Two things are left:

- "Conversion mapping" in [migration](../docs/migration.mara.md) does not name the refusal.
- Below a directory whose `.gitignore` is a FIFO or a device, such a document is still left out without a word. mara-635kdh covers that case.

- [ ] "Conversion mapping" says that a document below a directory whose name is not UTF-8 refuses the conversion
