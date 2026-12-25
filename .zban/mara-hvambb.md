---
title: test-changes shows no loss when one new test matches one lost test by name and another by file
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-qymvgx
created_at: 2026-12-25T15:41:51Z
---

Rename a test module and drop one of its two tests. `test-changes` then reports only `ambiguous` rows and no `loss`, although fewer tests exist. Someone who filters on `loss` misses the removed test. Both tests do appear as `ambiguous`, and the `complete` row shows the count going from 2 to 1.

```sh
mara --no-daemon project init --template lean
mkdir docs src
mara --no-daemon code add rust
echo 'mod old { #[test] fn a() {} #[test] fn b() {} }' > src/writer.rs
mara --no-daemon query execute verification-snapshot --input snapshot_revision=base --output base.json
echo 'mod new { #[test] fn a() {} }' > src/writer.rs
mara --no-daemon query view test-changes --input baseline=@base.json --complete baseline --input baseline_revision=base --input snapshot_revision=now --format json
```

The values of the rows:

```text
["ambiguous","test-unclear","a","old","src/writer.rs",1,1,0,"a","new","src/writer.rs",1,1,1]
["ambiguous","test-unclear","b","old","src/writer.rs",1,1,0,"a","new","src/writer.rs",1,1,1]
["complete","","base","","",0,2,0,"now","","",0,1,0]
```

When the new test is called `c` instead of `a`, the missing row appears: `["loss","test-shortfall","","","src/writer.rs",0,2,0,"","","",0,1,1]`.

Cause: the two `test-shortfall` rules count separately. The rule by name (`crates/mara/templates/lean/rules/changes.dl:747-751`) sets the new `a` against the old `a`. The rule by file (`:752-756`) sets the same new `a` against the old `b`, and leaves the old `a` out of the losses of the file. One new test therefore explains two lost ones. `.mara/rules/changes.dl` is a byte-identical copy with the same defect, and the audit reported each file separately.

REQ-LEAN-TEST-CHANGES in [compare revisions](../docs/comparison.mara.md) says that a `loss` row must appear when more tests are missing than new ones could replace.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This issue covers two of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] `test-changes` gives a `loss` row for the case above, and none when the new tests can replace every lost one
- [ ] The template and `.mara/rules/changes.dl` stay identical, and a test covers a new test that matches by name and by file
