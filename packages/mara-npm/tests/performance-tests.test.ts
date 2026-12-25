// The comparison of the performance tests that the jobs of a full CI run report
// (.github/scripts/performance-tests.mjs). The lists have the form that nextest prints. Each edit
// changes them as it changes the two builds of the binary.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test, type TestContext } from "vitest";
import { root } from "../scripts/packages.mjs";
import { environment, run, temporaryDirectory } from "./support.ts";

const script = path.join(root, ".github", "scripts", "performance-tests.mjs");
type Status = "runs" | "ignored" | "leaves";
type Tests = Record<string, Status>;
type Job = { result: string; outputs: Record<string, string> };

const list = (tests: Tests, status = "listed") => ({
  "rust-suites": {
    "mara::cli": { status: "listed", testcases: {} },
    "mara::performance": {
      status,
      testcases: Object.fromEntries(
        Object.entries(tests).map(([name, kind]) => [
          name,
          {
            kind: "test",
            ignored: kind === "ignored",
            "filter-match":
              kind === "runs"
                ? { status: "matches" }
                : { status: "mismatch", reason: kind === "ignored" ? "ignored" : "expression" },
          },
        ]),
      ),
    },
  },
});

async function report(t: TestContext, printed: unknown) {
  const cwd = temporaryDirectory(t);
  const file = path.join(cwd, "tests.json");
  fs.writeFileSync(file, JSON.stringify(printed));
  return run(process.execPath, [script, "report", file], { cwd, env: environment(cwd) });
}

async function compare(t: TestContext, needs: Record<string, Job>) {
  const cwd = temporaryDirectory(t);
  const env = environment(cwd, { NEEDS: JSON.stringify(needs) });
  return run(process.execPath, [script, "compare"], { cwd, env });
}

// The jobs of a full run whose builds hold these tests: two Native jobs and Release.
async function fullRun(t: TestContext, edit: { native?: Tests; release?: Tests } = {}) {
  const lists: Record<string, Tests> = {
    "native-x64-1": {
      "warm::edit": "runs",
      "warm_code::edit": "leaves",
      "work::counts": "leaves",
      "work::counts_64x": "ignored",
      "scaling::cli_growth_per_doubling": "ignored",
      ...edit.native,
    },
    "native-x64-2": {
      "warm::edit": "leaves",
      "warm_code::edit": "runs",
      "work::counts": "leaves",
      "work::counts_64x": "ignored",
      "scaling::cli_growth_per_doubling": "ignored",
      ...edit.native,
    },
    "release-x64": {
      "work::counts": "runs",
      "work::counts_64x": "ignored",
      "scaling::cli_growth_per_doubling": "leaves",
      ...edit.release,
    },
  };
  const needs: Record<string, Job> = {
    "hosts-x64-1": { result: "success", outputs: { suite: "hosts", scope: "full" } },
  };
  for (const [job, tests] of Object.entries(lists)) {
    const { status, stdout } = await report(t, list(tests));
    assert.equal(status, 0);
    const performance = stdout.match(/^performance=(.+)\n$/)?.[1];
    assert.ok(performance, "the report is one step output");
    const suite = job === "release-x64" ? "release" : "native";
    needs[job] = { result: "success", outputs: { suite, scope: "full", performance } };
  }
  return needs;
}

test("a full run passes when each performance test runs in one job", async (t) => {
  const { status, output } = await compare(t, await fullRun(t));
  assert.equal(status, 0, output);
  assert.match(output, /^3 of the 5 tests of mara::performance run in exactly one job\.$/m);
});

for (const [name, edit, problem] of [
  [
    "that only the debug build has, outside the modules of the filter",
    { native: { "code_warm::edit": "leaves" } },
    "code_warm::edit runs in no job",
  ],
  [
    "that the optimized build ignores",
    { release: { "work::counts": "ignored" } },
    "work::counts runs in no job",
  ],
  [
    "that the filter of the Release job leaves out",
    { release: { "work::counts": "leaves" } },
    "work::counts runs in no job",
  ],
  [
    "that is named like a growth test and that the optimized build lacks",
    { native: { "work::new_growth_per_doubling": "leaves" } },
    "work::new_growth_per_doubling runs in no job",
  ],
  [
    "that both builds run",
    { release: { "warm::edit": "runs" } },
    "warm::edit runs in native-x64-1 and release-x64",
  ],
] as const satisfies [string, { native?: Tests; release?: Tests }, string][]) {
  test(`a full run fails on a test ${name}`, async (t) => {
    const { status, stderr } = await compare(t, await fullRun(t, edit));
    assert.equal(status, 1);
    assert.equal(stderr.split("\n")[0], problem);
  });
}

test("a full run fails when a job reports no tests or an empty list", async (t) => {
  const needs = await fullRun(t);
  const empty = JSON.stringify({ runs: [], leaves: [], ignored: [] });
  for (const job of ["native-x64-1", "release-x64"]) {
    // Each fails for its own reason. A comparison that skipped such a job could still fail here
    // for another one, and would pass where the job's tests also run elsewhere.
    for (const [performance, reason] of [
      ["", `${job} reports no tests`],
      [empty, `the report of ${job} is empty`],
      ["{}", `the report of ${job} has no list "runs"`],
      ["{", "JSON"],
    ]) {
      const outputs = { ...needs[job].outputs, performance };
      const { status, output } = await compare(t, { ...needs, [job]: { ...needs[job], outputs } });
      assert.notEqual(status, 0, `${job} with ${performance}`);
      assert.ok(output.includes(reason), `${job} with ${performance}: ${output}`);
    }
    const others = Object.entries(needs).filter(([name]) => name !== job);
    assert.notEqual((await compare(t, Object.fromEntries(others))).status, 0, `without ${job}`);
  }
});

test("the suite that a job states decides whether it owes a report, not its name", async (t) => {
  const needs = await fullRun(t, { release: { "warm_code::edit": "runs" } });
  const { "native-x64-2": native, ...others } = needs;
  // Under another name the job still reports for Native, so the comparison still reads it.
  const renamed = await compare(t, { ...others, "debug-x64-2": native });
  assert.equal(renamed.status, 1);
  assert.equal(
    renamed.stderr.split("\n")[0],
    "warm_code::edit runs in debug-x64-2 and release-x64",
  );
  // A job of no known suite could hide a report, so it fails the check.
  for (const suite of ["debug", "", undefined]) {
    const outputs = { ...native.outputs, suite } as Record<string, string>;
    const { status, output } = await compare(t, {
      ...needs,
      "native-x64-2": { ...native, outputs },
    });
    assert.notEqual(status, 0, `the suite ${suite}`);
    assert.match(output, /native-x64-2 states the unknown suite/);
  }
});

test("a run that is not full needs no report, but every job must state the same scope", async (t) => {
  const jobs = (...scopes: string[]) =>
    Object.fromEntries(
      ["hosts-x64-1", "native-x64-1", "release-x64"].map((job, index) => [
        job,
        { result: "success", outputs: { scope: scopes[index], performance: "" } },
      ]),
    );
  for (const scope of ["validate", "suites", "affected"])
    assert.equal((await compare(t, jobs(scope, scope, scope))).status, 0, scope);
  for (const scopes of [
    ["full", "validate", "full"],
    ["suites", "", "suites"],
    ["", "", ""],
  ])
    assert.equal((await compare(t, jobs(...scopes))).status, 1, scopes.join());
  assert.equal((await compare(t, {})).status, 1);
});

test("a job cannot report from a list without the tests of the binary", async (t) => {
  for (const printed of [list({}), list({}, "skipped"), { "rust-suites": {} }, {}])
    assert.notEqual((await report(t, printed)).status, 0);
});
