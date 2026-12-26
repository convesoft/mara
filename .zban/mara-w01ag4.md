---
title: The test of pgTAP markers fails with no rows on a busy machine
status: todo
type: bug
tags:
  - slop-audit
related:
  - mara-ckfy81
created_at: 2026-12-26T11:29:30Z
---

`postgres::pgtap_assertions_and_test_functions_are_tests_that_own_their_markers` (suite `code`) fails now and then on code that did not change, and its message does not say why. It failed twice during unrelated work, both times on a machine with other work, and passed on every rerun alone.

It fails when several copies share one CPU:

```sh
pnpm nx run mara:build
bin=$(cargo nextest list -p mara --test code --list-type binaries-only --message-format json | jq -r '."rust-binaries"[]."binary-path"')
cd crates/mara
for i in 1 2 3 4 5 6; do
  taskset -c 0 "$bin" --exact postgres::pgtap_assertions_and_test_functions_are_tests_that_own_their_markers &
done
wait
```

Three of the six failed at `crates/mara/tests/code/postgres.rs:503`, with `left: []` where the rows of the test functions are expected. Alone the test takes about 2.6 s.

Cause: probably a time limit of the grammar, which counts wall-clock time. A parse may take 1 s plus one second per 256 KiB (`crates/mara/src/grammar.rs:68-70`). Loading may take 10 s in the product, but 60 s in this suite (`LOAD_MS` in `crates/mara/tests/code/main.rs:86`), so the limit of the parse is the likelier one. After either one the file has no declarations, and Mara says so in an `unavailable-grammar` diagnostic. The helper `declarations::rows` (`crates/mara/tests/code/declarations.rs:105`) reads only the rows, so the test drops the diagnostic. Which of the limits is hit was not found out.

mara-ckfy81 closed the same kind of failure for the shell grammar. See REQ-TEST-DECLARATIONS in [results](../docs/results.mara.md) and ADR-GRAMMAR-WATCHDOG-THREAD in [code](../docs/code.mara.md).

Checked: reproduced at `9c3a8261` with the commands above, on a machine with 8 cores. The Rust code is the same at `ac3da879`.

- [ ] The test prints the diagnostics of an answer without rows
- [ ] The limit that is hit is named here
- [ ] The test passes with six copies on one CPU. The limits of the product and the expected rows stay as they are
