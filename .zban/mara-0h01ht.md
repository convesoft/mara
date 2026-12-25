---
title: A comment before a JavaScript or TypeScript test title can give its pass to another test on the line
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-jkdzkt
  - mara-jbpezf
created_at: 2026-12-25T15:41:51Z
---

The test queries do not see a call such as `test(/* label */ "beta", …)`. When another test with a computed title starts on the same line, the result of `beta` counts for that other test. The `tests-passed` gate then passes a requirement whose linked test never ran. It takes all three together: two tests on one line, a computed title on the linked one and a comment before the title of the other.

```sh
mara --no-daemon project init --template lean
mara --no-daemon code add javascript
mkdir docs web
printf '## T\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-CAFE |\n| Status | Accepted |\n| Enforcement | Behavioral |\n\nx\n' > docs/a.mara.md
mara --no-daemon project fix
printf 'if (alpha) {\n// @mara verifies REQ-CAFE\ntest(first, () => {}); } test(/* label */ "beta", () => {});\n' > web/a.test.js
echo '[["run","now","web/a.test.js:3 beta",1,"pass","web/a.test.js",3,"","beta"]]' > cases.json
mara --no-daemon query gate tests-passed --id REQ-CAFE --input candidate=now --input test_case=@cases.json --complete test_case --complete candidate
```

This prints `gate tests-passed: passed` and exits 0. Without the comment it prints `failed` and exits 1, because the case fits both tests:

```text
condition linked_test_not_passed(01MAPXPKXMNKSC85VQHFMGZYCS, web/a.test.js, 3, first, web/a.test.js:3 beta, ambiguous)
```

`mara code add typescript` with `web/a.test.ts` gives the same two outcomes.

Cause: the anchor `.` at `queries/javascript/tests.scm:9` requires the title to be the first named node of the arguments, and a comment is a named node. `queries/typescript/tests.scm:9` has the same pattern and the same defect. A test holds the two files equal apart from the expressions that only TypeScript has. The patterns for `test.each` and for suites in both files use the same anchor and were not run.

See REQ-TEST-DECLARATIONS and REQ-LEAN-TEST-GATE in [test results](../docs/results.mara.md).

Checked: The audit at `11355cbd` reported 409 bugs and checked a sample of 72 a second time. This issue covers two of the checked ones that held. Reproduced twice with `mara` 0.4.1-rc.3 in a disposable project: by the audit's second check and again when this issue was filed. The product code is the same at `11355cbd` and on `main` at `dd96849d`.

- [ ] Both queries find a test, a table test and a suite with a comment before the title
- [ ] The catalog, `.mara/config.toml` and `docs/results.mara.md` name the commit of the new queries
- [ ] A test covers the comment in both languages
