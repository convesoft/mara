// scripts/test-evidence.mjs (ADR-TEST-EVIDENCE) in a disposable repository, with stand-ins for
// `pnpm` (Vitest) and `cargo` (`nextest`, `metadata`, and `mara`), whose suites write the reports
// of a plan and whose `mara` reads them as rows and answers each query with the rows of the plan,
// two to a page. The nextest report holds its rows behind the ID of its run, as nextest writes it.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { type TestContext, test } from "vitest";
import { environment, git, run, temporaryDirectory } from "./support.ts";

const SCRIPT = fileURLToPath(new URL("../../../scripts/test-evidence.mjs", import.meta.url));
const NEXTEST = "target/nextest/default/junit.xml";
const NPM = "target/vitest/mara-npm.json";
const HARNESS = "mara-engine::diagnostic_memory diagnostic_memory";

type Row = (string | number)[];

interface Plan {
  // What the test runners write, by path, before they exit with the status.
  writes: Record<string, unknown>;
  status: number;
  // Exit status for `cargo test --doc` when it differs from `status`.
  doctestStatus?: number;
  // The run ID that nextest prints, where another run wrote the JUnit report.
  printed?: string;
  answers: Record<string, Row[]>;
}

const caseRow = (name: string): Row => ["run", "candidate", name, 1, "pass", "a", 1, "", name];
const linked = (state: string): Row => ["mid", "REQ-A", "a.test.ts", 3, "adds", "adds", state];
const executed = (state: string, missing = ""): Row =>
  missing === ""
    ? ["a.test.ts", 3, "", "adds", 1, 1, "adds", state, ""]
    : ["", 0, "", "", 0, 0, "", state, missing];

const passing: Plan = {
  writes: { [NEXTEST]: [caseRow(HARNESS)], [NPM]: [caseRow("adds")] },
  status: 0,
  answers: {
    "test-results": [linked("pass"), linked("pass"), linked("not_run")],
    "test-execution": [executed("pass")],
    "unmatched-cases": [[HARNESS, "no_declaration"]],
  },
};

const PNPM = `#!/usr/bin/env node
const fs = require("node:fs");
const path = require("node:path");
const plan = JSON.parse(fs.readFileSync(process.env.PLAN, "utf8"));
fs.appendFileSync(process.env.CALLS, JSON.stringify(["pnpm", ...process.argv.slice(2)]) + "\\n");
for (const [name, content] of Object.entries(plan.writes)) {
  if (name.endsWith(".xml")) continue;
  const file = name === "${NPM}" ? process.env.MARA_NPM_TEST_REPORT : name;
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, typeof content === "string" ? content : JSON.stringify(content));
}
process.exit(plan.status);
`;

const CARGO = `#!/usr/bin/env node
const fs = require("node:fs");
const path = require("node:path");
const plan = JSON.parse(fs.readFileSync(process.env.PLAN, "utf8"));
const args = process.argv.slice(2);
if (args[0] === "metadata") {
  console.log(JSON.stringify({ packages: [{ name: "mara-engine" }] }));
  process.exit();
}
if (args[0] === "nextest") {
  fs.appendFileSync(process.env.CALLS, JSON.stringify(["cargo", ...args]) + "\\n");
  console.log("Nextest run ID " + (plan.printed ?? "run-1") + " with nextest profile: default");
  for (const [name, content] of Object.entries(plan.writes)) {
    if (!name.endsWith(".xml")) continue;
    fs.mkdirSync(path.dirname(name), { recursive: true });
    fs.writeFileSync(name, '<testsuites name="nextest-run" uuid="run-1">\\n' + JSON.stringify(content));
  }
  process.exit(plan.status);
}
if (args[0] === "test") {
  fs.appendFileSync(process.env.CALLS, JSON.stringify(["cargo", ...args]) + "\\n");
  process.exit(plan.doctestStatus ?? plan.status);
}
const mara = args.slice(args.indexOf("--") + 1);
fs.appendFileSync(process.env.CALLS, JSON.stringify(mara) + "\\n");
if (mara[0] === "results") {
  console.log(fs.readFileSync(mara[2], "utf8").split("\\n").at(-1));
} else {
  const rows = plan.answers[mara[2]];
  const at = mara.includes("--cursor") ? Number(mara[mara.indexOf("--cursor") + 1]) : 0;
  const next = at + 2 < rows.length ? String(at + 2) : null;
  const page = rows.slice(at, at + 2).map((values) => ({ values }));
  console.log(JSON.stringify({ rows: page, next_cursor: next }));
}
`;

function project(t: TestContext) {
  const directory = temporaryDirectory(t);
  const root = path.join(directory, "project");
  const bin = path.join(directory, "bin");
  const write = (file: string, text: string, mode = 0o644) => {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, text, { mode });
  };
  write(path.join(bin, "pnpm"), PNPM, 0o755);
  write(path.join(bin, "cargo"), CARGO, 0o755);
  write(path.join(root, "souffle", "cached.sh"), "#!/bin/sh\n", 0o755);
  fs.mkdirSync(path.join(root, "scripts"), { recursive: true });
  fs.copyFileSync(SCRIPT, path.join(root, "scripts", "test-evidence.mjs"));
  write(path.join(root, ".gitignore"), "/target/\n");
  const base = environment(directory);
  const env = {
    ...base,
    PATH: `${bin}${path.delimiter}${base.PATH}`,
    PLAN: path.join(directory, "plan.json"),
    CALLS: path.join(directory, "calls"),
  };
  git(root, env, "init", "--quiet");
  git(root, env, "add", "--all");
  git(root, env, "commit", "--quiet", "--message", "first");
  const evidence = path.join(root, "target", "evidence");
  return {
    commit: git(root, env, "rev-parse", "HEAD"),
    write: (file: string, text: string) => write(path.join(root, file), text),
    evidence,
    read: (name: string) => JSON.parse(fs.readFileSync(path.join(evidence, name), "utf8")),
    async run(plan: Plan, ...args: string[]) {
      fs.writeFileSync(env.PLAN, JSON.stringify(plan));
      fs.writeFileSync(env.CALLS, "");
      const result = await run(path.join(root, "scripts", "test-evidence.mjs"), args, {
        cwd: directory,
        env,
      });
      const calls: string[][] = fs
        .readFileSync(env.CALLS, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line));
      return { ...result, calls };
    },
  };
}

const marksComplete = (calls: string[][]) => calls.some((call) => call.includes("--complete"));
const maraCalls = (calls: string[][]) =>
  calls.filter((call) => call[0] !== "cargo" && call[0] !== "pnpm");

// @mara verifies ADR-TEST-EVIDENCE
test("one run combines the reports of every suite for one candidate", async (t) => {
  const { commit, read, run } = project(t);
  const { status, output, calls } = await run(passing);
  assert.equal(status, 0, output);
  assert.deepEqual(calls[0], [
    "cargo",
    "nextest",
    "run",
    "--locked",
    "--no-tests",
    "pass",
    "--workspace",
  ]);
  assert.deepEqual(calls[1], ["cargo", "test", "--locked", "--workspace", "--doc"]);
  assert.deepEqual(calls[2], [
    "pnpm",
    "exec",
    "vitest",
    "run",
    "--config",
    "packages/mara-npm/vitest.config.ts",
  ]);
  assert.deepEqual(read("cases.json"), [caseRow(HARNESS), caseRow("adds")]);
  for (const [name, rows] of Object.entries(passing.answers)) {
    assert.deepEqual(read(`${name}.json`), rows);
  }
  assert.deepEqual(read("run.json"), {
    candidate: commit,
    suites: ["crates", "mara-npm"],
    passed: true,
    complete: true,
  });
  const reads = calls.filter((call) => call[0] === "results");
  assert.deepEqual(
    reads.map((call) => call[call.indexOf("--candidate") + 1]),
    [commit, commit],
  );
  const queries = maraCalls(calls).filter((call) => call[0] !== "results");
  assert.deepEqual(
    new Set(queries.map((call) => call.slice(0, 3).join(" "))),
    new Set([
      "query view test-results",
      "query view test-execution",
      "query execute unmatched-cases",
    ]),
  );
  for (const call of queries) {
    assert.ok(call.includes(`candidate=${commit}`) && call.includes("--complete"), `${call}`);
  }
  assert.match(output, /2 pass/);
  assert.match(output, /not_run REQ-A a\.test\.ts:3/);
  assert.match(output, /no_declaration mara-engine::diagnostic_memory .*own test harness/);
});

// @mara verifies ADR-TEST-EVIDENCE
test("the report of an earlier run never stands for a suite that wrote none", async (t) => {
  const { evidence, run } = project(t);
  const { [NEXTEST]: engine, [NPM]: npm } = passing.writes;
  for (const [missing, writes] of [
    ["mara-npm", { [NEXTEST]: engine }],
    ["crates", { [NPM]: npm }],
  ] as const) {
    for (const status of [0, 1]) {
      assert.equal((await run(passing)).status, 0);
      // After a run that wrote every report, and again after one that did not.
      for (let repeat = 0; repeat < 2; repeat++) {
        const result = await run({ ...passing, writes, status });
        assert.equal(result.status, 1, result.output);
        assert.match(result.stderr, new RegExp(`no evidence: no report of ${missing}$`, "m"));
        assert.equal(fs.existsSync(evidence), false);
        assert.equal(maraCalls(result.calls).length, 0, "nothing was read");
      }
    }
  }
});

// @mara verifies ADR-TEST-EVIDENCE
test("a report that another run left during this one is no evidence", async (t) => {
  const { evidence, read, run } = project(t);
  // A focused run of the npm tests writes its report to the usual place.
  const focused = { ...passing.writes, "target/vitest/./mara-npm.json": [caseRow("focused")] };
  assert.equal((await run({ ...passing, writes: focused })).status, 0);
  assert.deepEqual(read("cases.json"), [caseRow(HARNESS), caseRow("adds")]);

  const { status, stderr, calls } = await run({ ...passing, printed: "run-2" });
  assert.equal(status, 1);
  assert.match(stderr, /another run replaced the report of crates/);
  assert.equal(fs.existsSync(evidence), false);
  assert.equal(maraCalls(calls).length, 0, "nothing was read");
});

// @mara verifies ADR-TEST-EVIDENCE
test("a failed run fails and its reports are not marked complete", async (t) => {
  const { read, run } = project(t);
  for (const plan of [
    { ...passing, status: 1 },
    { ...passing, doctestStatus: 1 },
  ]) {
    const { status, output, calls } = await run(plan);
    assert.equal(status, 1);
    assert.match(output, /a suite failed/);
    assert.equal(marksComplete(calls), false);
    assert.equal(read("run.json").complete, false);
  }
});

// @mara verifies ADR-TEST-EVIDENCE
test("the run of some suites is partial and leaves out the other reports", async (t) => {
  const { read, run } = project(t);
  assert.equal((await run(passing)).status, 0);
  const { status, output, calls } = await run(
    {
      writes: { [NPM]: [caseRow("adds")] },
      status: 0,
      answers: {
        "test-results": [linked("pass"), linked("unavailable")],
        "test-execution": [executed("pass"), executed("unavailable", "test_case")],
        "unmatched-cases": [],
      },
    },
    "mara-npm",
  );
  assert.equal(status, 0, output);
  assert.deepEqual(calls[0], [
    "pnpm",
    "exec",
    "vitest",
    "run",
    "--config",
    "packages/mara-npm/vitest.config.ts",
  ]);
  assert.deepEqual(read("cases.json"), [caseRow("adds")]);
  assert.equal(marksComplete(calls), false);
  assert.match(output, /PARTIAL evidence, only of mara-npm/);
  assert.match(output, /missing: test_case/);

  const singleCrate = await run(
    {
      ...passing,
      writes: { [NEXTEST]: [caseRow(HARNESS)] },
    },
    "mara-engine",
  );
  assert.equal(singleCrate.status, 0, singleCrate.output);
  assert.deepEqual(singleCrate.calls[0], [
    "cargo",
    "nextest",
    "run",
    "--locked",
    "--no-tests",
    "pass",
    "-p",
    "mara-engine",
  ]);
  assert.deepEqual(singleCrate.calls[1], [
    "cargo",
    "test",
    "--locked",
    "-p",
    "mara-engine",
    "--doc",
  ]);
  assert.equal(marksComplete(singleCrate.calls), false);

  assert.equal((await run(passing, "mara-browser")).status, 2);
});

// @mara verifies ADR-TEST-EVIDENCE
test("a contradicted contract and an unexplained case fail the run", async (t) => {
  const { run } = project(t);
  const answer = (name: string, rows: Row[]): Plan => ({
    ...passing,
    answers: { ...passing.answers, [name]: rows },
  });
  const plans: [Plan, RegExp][] = [
    [answer("test-results", [linked("flaky")]), /REQ-A: flaky a\.test\.ts:3/],
    [
      answer("unmatched-cases", [
        [HARNESS, "no_declaration"],
        ["other", "ambiguous"],
      ]),
      /unmatched case: ambiguous other/,
    ],
    [
      { ...passing, writes: { ...passing.writes, [NEXTEST]: [caseRow("tests")] } },
      /not reported: mara-engine::diagnostic_memory/,
    ],
  ];
  for (const [plan, expected] of plans) {
    const { status, stderr } = await run(plan);
    assert.equal(status, 1);
    assert.match(stderr, expected);
  }
});

// @mara verifies ADR-TEST-EVIDENCE
test("a standalone check is left to its command, and any other marker without a test fails", async (t) => {
  const { run } = project(t);
  const marked = (file: string, state: string): Row => ["mid", "REQ-A", file, 3, "", "", state];
  const answer = (...rows: Row[]): Plan => ({
    ...passing,
    answers: { ...passing.answers, "test-results": rows },
  });
  const checks = await run(
    answer(
      marked("reference/cli.mjs", "not_a_test"),
      marked("reference/blood.mjs", "not_a_test"),
      marked("reference/daemon.mjs", "not_a_test"),
      marked("reference/json.mjs", "not_a_test"),
      marked(".agents/skills/verify-writes/Writes.tla", "not_a_test"),
    ),
  );
  assert.equal(checks.status, 0, checks.output);
  assert.match(checks.output, /not_a_test REQ-A reference\/cli\.mjs:3 \(run `dev verify cli`\)/);
  assert.match(
    checks.output,
    /not_a_test REQ-A reference\/blood\.mjs:3 \(run `dev verify blood`\)/,
  );
  assert.match(
    checks.output,
    /not_a_test REQ-A reference\/daemon\.mjs:3 \(run `dev verify daemon`\)/,
  );
  assert.match(checks.output, /not_a_test REQ-A reference\/json\.mjs:3 \(run `dev verify json`\)/);
  assert.match(checks.output, /Writes\.tla:3 \(run `dev verify writes`\)/);

  for (const row of [
    marked("reference/cases.mjs", "not_a_test"),
    marked("reference/cli.mjs", "fail"),
    marked("reference/blood.mjs", "fail"),
  ]) {
    const { status, stderr } = await run(answer(row));
    assert.equal(status, 1);
    assert.match(stderr, /REQ-A: (not_a_test|fail) reference\//);
  }
});

// @mara verifies ADR-TEST-EVIDENCE
test("uncommitted source has a name of its own and may not change during the run", async (t) => {
  const { commit, evidence, read, run, write } = project(t);
  write("new.txt", "one\n");
  assert.equal((await run(passing)).status, 0);
  const { candidate } = read("run.json");
  assert.match(candidate, new RegExp(`^${commit}\\+tree\\.[0-9a-f]{40}$`));
  write("new.txt", "two\n");
  assert.equal((await run(passing)).status, 0);
  assert.notEqual(read("run.json").candidate, candidate);

  const changing = { ...passing, writes: { ...passing.writes, "new.txt": "three" } };
  const { status, stderr } = await run(changing);
  assert.equal(status, 1);
  assert.match(stderr, /the source changed during the run/);
  assert.equal(fs.existsSync(evidence), false);
});
