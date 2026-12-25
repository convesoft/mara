---
title: A pgTAP function result can pass an unrelated test in another language
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-xb8wrv
  - mara-k4j58r
created_at: 2026-12-25T15:41:51Z
---

The `tests-passed` gate can pass a requirement whose only linked test never ran. It needs a pgTAP function that passed under `runtests()`, no indexed file that declares this function, and a top-level test in another language whose title is exactly the schema-qualified name of the function.

Run this in an empty directory, with `$REPO` set to a checkout of this repository:

```sh
mara --no-daemon project init --template lean
mara --no-daemon code add typescript
mkdir docs web target
printf '## T\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-TOTAL |\n| Status | Draft |\n\nx\n' > docs/a.mara.md
mara --no-daemon project fix
printf '// @mara verifies REQ-TOTAL\ntest("app.test_total", () => { expect(1).toBe(2); });\n' > web/total.test.ts
cp -r "$REPO/crates/mara/tests/fixtures/results/pg_prove/tap" target/tap
mara --no-daemon results read target/tap --reporter pg_prove --candidate c1 --output target/cases.json
mara --no-daemon query gate tests-passed --id REQ-TOTAL --input candidate=c1 --input test_case=@target/cases.json --complete test_case --complete candidate
```

```text
gate tests-passed: passed
docs/a.mara.md:1: REQ-TOTAL (requirement) T: passed
```

The exit status is 0. The linked Vitest test would fail, since it expects 1 to be 2, and no report of Vitest was given.

Cause: `place` at `crates/mara/templates/lean/rules/results.dl:30-32` puts a `runtests()` case into any file that has a top-level test of that name, whatever its language. `.mara/rules/results.dl` is an identical copy. [Test results](../docs/results.mara.md) says that such a case counts for the function in any file, and is `unknown_file` when no file declares the function.

See REQ-LEAN-TEST-RESULTS and REQ-LEAN-TEST-GATE.

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This is one of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] A `runtests()` case counts only for a declaration of a PostgreSQL function, and is `unknown_file` when there is none
- [ ] Both copies of the rule stay identical, and a test covers a test of the same name in another language
