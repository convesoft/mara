---
title: project convert overwrites a file that already exists at .mara/schema.toml
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-wjy3sh
  - mara-gsdycs
created_at: 2026-12-25T15:41:52Z
---

`project convert` writes the new schema to `.mara/schema.toml` without looking at what is there. An unrelated file of that name is replaced without a warning. If a 0.3.0 project keeps its YAML schema under that name, the conversion replaces it, and a conversion that stops right after that cannot be run again. 0.3.0 never created a schema under that name by default, but it did accept one.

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
echo '# my unrelated file' > .mara/schema.toml
mara --no-daemon project convert
head -2 .mara/schema.toml
```

```text
format_version = 1
statuses = ["draft"]
```

The exit status is 0 and no line of the output mentions the replaced file.

The second case: name the YAML schema `.mara/schema.toml`, set `schema = ".mara/schema.toml"` in `.mara/project.toml` and convert. Then delete `.mara/config.toml`, which is the state that a stop before the last file leaves, and convert again:

```text
.mara/schema.toml:1: error[invalid-value]: .mara/schema.toml is not a 0.3.0 schema: it has no `flavours` or `relations`
```

Cause: `crates/mara/src/convert.rs:117-130` reads the old schema from its configured path. Line 170 takes whatever is at `.mara/schema.toml` as the file to replace, and lines 238-248 write over it. Nothing compares the two paths or checks the content. A rerun must still accept a `.mara/schema.toml` that the interrupted run wrote.

See ADR-CONVERSION-RERUN and REQ-CONVERT-DIRECTIVE-CORPUS in [migration](../docs/migration.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`. The stop in the second case was simulated by deleting the file.

- [ ] The conversion never replaces a `.mara/schema.toml` that it did not write itself without saying so
- [ ] A 0.3.0 schema stored as `.mara/schema.toml` converts, and a rerun after a stop at any file completes
- [ ] Tests cover both cases
