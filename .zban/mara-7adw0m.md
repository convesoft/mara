---
title: Check how LSpec candidate files affect test credit
status: todo
type: task
discovered_from: mara-sryn9a
created_at: 2026-12-28T16:18:11Z
---

mara-sryn9a distinguishes actual test locations in a Blood report from a list of possible files. LSpec names every supplied file without a line. If one file is outside the index, determine whether a case could give credit to the wrong test. A list of possible files alone cannot prove that each has a test.

Exercise REQ-READ-TEST-REPORT, REQ-LEAN-TEST-EXECUTION and REQ-LEAN-TEST-GATE with an actual LSpec report and two sources. Compare one matching test, duplicate tests and a source outside the index. Check results and gate decisions in a disposable project. Recommend a runner-specific resolution only if an incorrect pass is reproducible. Keep the report format and the other readers unchanged.
