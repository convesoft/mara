---
title: project convert skips the documents of an include pattern with ./ or an empty part
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-wjy3sh
  - mara-gsdycs
created_at: 2026-12-25T15:41:52Z
---

0.3.0 accepted include patterns such as `./docs/*.mara.md` and `docs//*.mara.md`. `project convert` matches no document with them. It exits 0, converts nothing, does not report it and writes a configuration that every later command rejects. The documents keep their contents, so the user can correct the pattern, delete the new files and convert again.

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
sed -i 's|\*\*/\*.mara.md|./docs/*.mara.md|' .mara/project.toml
mkdir docs
cat > docs/a.mara.md <<'E'
# REQ-A

:::mara requirement REQ-A
:mid: 01M7FX0D000000000000000001
:title: Item REQ-A
:status: draft

Body.
:::
E
mara --no-daemon project convert     # exit 0
grep -c :::mara docs/a.mara.md       # 1: not converted
mara --no-daemon project validate    # exit 1
```

```text
.mara/config.toml:6: error[invalid-value]: `include` must be relative to the project root, with `/` between non-empty parts and no `.` or `..` part: `./docs/*.mara.md`
```

Cause: `patterns` at `crates/mara/src/convert/discover.rs:128` compiles the pattern as written, and `crates/mara/src/convert/config.rs:243-252` writes it into the new configuration as written. 0.3.0 removed `.` and empty parts first (`normalize_project_relative_pattern`, `v0.3.0:src/lib.rs:1710-1718`).

See REQ-CONVERT-DIRECTIVE-CORPUS in [migration](../docs/migration.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`. The pattern `docs//*.mara.md` was run only by the second check of the audit.

- [ ] The conversion reads such a pattern as 0.3.0 did, and the new configuration holds a pattern that 0.4 accepts
- [ ] A test covers `./docs/*.mara.md` and `docs//*.mara.md`
