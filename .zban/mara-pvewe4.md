---
title: verification-changes hides a lost marker when another marker in the same file changed
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-3bpffp
created_at: 2026-12-25T15:41:51Z
---

A file has two identical markers that belong to no declaration. Change one and delete the other. `verification-changes` reports only that the first was retargeted, as `review`, and says nothing of the deleted one. The lost check is not listed.

```sh
mara --no-daemon project init --template lean
mkdir docs src
printf '<a id="01M7FX0A000000000000000001"></a>\n\n## A\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-A |\n| Status | Draft |\n\nBody.\n' > docs/a.mara.md
printf '\n[code]\nformat_version = 1\n[code.languages.rust]\ninclude = ["src/**/*.rs"]\ncomment_prefixes = ["//"]\n' >> .mara/config.toml
printf '// @mara verifies REQ-A\n\n// @mara verifies REQ-A\n' > src/a.rs
mara --no-daemon query execute verification-snapshot --input snapshot_revision=base --output base.json
printf '// @mara enforces REQ-A\n\n\n' > src/a.rs
mara --no-daemon query view verification-changes --input baseline=@base.json --complete baseline --input baseline_revision=base --input snapshot_revision=now --format json
```

Besides the `complete` row there is one row, and it names line 1 only:

```text
["01M7FX0A000000000000000001","REQ-A","review","link-retargeted","01M7FX0A000000000000000001","REQ-A","","verifies","","src/a.rs",1,"enforces REQ-A","src/a.rs",1,"REQ-A"]
```

When only line 3 is deleted, the view gives two `ambiguous` `link-unclear` rows, for lines 1 and 3.

Cause: the `link-lost` rule at `crates/mara/templates/lean/rules/changes.dl:441` negates `retargeted` with a wildcard for the old line. The rule for markers without a declaration (`:405-410`) derives `retargeted` for line 1, and this suppresses the loss of line 3. `.mara/rules/changes.dl` is an identical copy.

See REQ-LEAN-VERIFICATION-CHANGES in [compare revisions](../docs/comparison.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] The view reports the marker on line 3 as lost or unclear in the case above
- [ ] Both copies of the rules stay identical, and a test covers one changed and one deleted marker in a file
