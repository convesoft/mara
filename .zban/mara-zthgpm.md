---
title: One very long bare ID makes project validate fail without showing any diagnostic
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-000f9q
created_at: 2026-12-25T15:41:51Z
---

When a relation row holds a bare ID of more than about 65,000 characters, `project validate` fails with `record-too-large` and shows no diagnostic of the project, not even those of other files. Shorter values still give a message far longer than the documented limit.

```sh
mara --no-daemon project init --template lean
mkdir docs
{ printf '<a id="01M7FX0A000000000000000001"></a>\n\n## Cafe\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-CAFE |\n| Status | Draft |\n| Derives from | REQ-'
  head -c 70000 /dev/zero | tr '\0' A
  printf ' |\n\nBody.\n'; } > docs/a.mara.md
mara --no-daemon project validate
```

```text
mara: error[record-too-large]: the diagnostic at docs/a.mara.md:9 does not fit a page of 65536 bytes
```

The exit status is 1. With `--format json` the `diagnostics` of the error are empty.

Cause: the `bare-id-value` message at `crates/mara-engine/src/validation/checks.rs:384-387` holds the value as written. The function `quote` in the same file (`:682-687`) shortens a value to 100 characters, and this message does not use it.

[Validation](../docs/validation.mara.md) says that a message quotes at most 100 characters of a value.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] The `bare-id-value` message quotes at most 100 characters of the value
- [ ] `project validate` reports the row above and the other diagnostics of the project
