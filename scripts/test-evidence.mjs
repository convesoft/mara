#!/usr/bin/env node
// Runs the test suites and gives their reports to Mara as the evidence of one candidate, as
// docs/distribution.mara.md (Combine the local test reports) specifies.
//
//   test-evidence.mjs                every suite of `pnpm run test`
//   test-evidence.mjs <project>...   only the suites of these Nx projects: partial evidence
//
// It writes the rows of `test-results`, `test-execution` and `unmatched-cases` to target/evidence/
// and exits 1 if a suite failed or left no report of this run, the source changed during the run, a linked
// test did not hold, or a case fits no test in source and is not listed below.

import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const target = path.join(root, "target");
const evidence = path.join(target, "evidence");
const vitestSuite = "mara-npm";

// Cases of a binary with a test harness of its own, which source declares nowhere as a test, by
// the project that runs them. Each must be reported when its project ran.
const harnessCases = { "mara-engine": ["mara-engine::diagnostic_memory diagnostic_memory"] };

// States of a linked test that contradict its contract. `not_run`, `unavailable` and `skipped` are
// missing evidence, which the summary shows without failing.
const contradictions = ["fail", "error", "flaky", "ambiguous", "stale", "not_a_test"];

const env = { ...process.env };
// Another profile can leave out tests.
delete env.NEXTEST_PROFILE;

const capture = (command, args, more = {}) =>
  execFileSync(command, args, {
    cwd: root,
    env: { ...env, ...more },
    encoding: "utf8",
    maxBuffer: 1 << 30,
    stdio: ["ignore", "pipe", "inherit"],
  });

function stop(message, status = 1) {
  console.error(`test-evidence: ${message}`);
  process.exit(status);
}

/** The commit when the files are those of the commit, else that and the tree of the files. */
function sourceName(scratch) {
  const index = { GIT_INDEX_FILE: path.join(scratch, "index") };
  capture("git", ["read-tree", "HEAD"], index);
  capture("git", ["add", "--all"], index);
  const tree = capture("git", ["write-tree"], index).trim();
  const [commit, committed] = capture("git", ["rev-parse", "HEAD", "HEAD^{tree}"]).split("\n");
  return tree === committed ? commit : `${commit}+tree.${tree}`;
}

const mara = (...args) =>
  JSON.parse(
    // The binary of this checkout, with the features that nextest builds (ADR-NX-RUST-TASKS). Its
    // daemon keeps the rows of a query for the next page, which `--no-daemon` would evaluate again.
    capture("cargo", ["run", "--locked", "--quiet", "--bin", "mara", "--", ...args]),
  );

/** Every row of a query or view, over all its pages. */
function rowsOf(kind, name, inputs) {
  const rows = [];
  let cursor = null;
  do {
    const next = cursor === null ? [] : ["--cursor", cursor];
    const page = mara(
      "query",
      kind,
      name,
      ...inputs,
      "--limit",
      "100",
      "--format",
      "json",
      ...next,
    );
    rows.push(...page.rows.map((row) => row.values));
    cursor = page.next_cursor;
  } while (cursor !== null);
  return rows;
}

const count = (states) =>
  Object.entries(Object.groupBy(states, (state) => state))
    .map(([state, all]) => `${all.length} ${state}`)
    .sort()
    .join(", ") || "none";

/** Runs the suites and gives their status and output, which it also prints. */
async function runSuites(args, more) {
  const child = spawn("pnpm", ["run", "test", ...args], {
    cwd: root,
    env: { ...env, ...more },
    stdio: ["inherit", "pipe", "pipe"],
  });
  const output = [];
  for (const stream of ["stdout", "stderr"]) {
    child[stream].on("data", (chunk) => {
      output.push(chunk);
      process[stream].write(chunk);
    });
  }
  const [status] = await once(child, "close");
  return { passed: status === 0, output: Buffer.concat(output).toString() };
}

async function main(scratch) {
  const metadata = capture("cargo", ["metadata", "--format-version", "1", "--no-deps"]);
  const crates = JSON.parse(metadata).packages.map((crate) => crate.name);
  const reports = new Map(
    crates.map((crate) => [crate, path.join(target, "nx-rust", "junit", `${crate}.xml`)]),
  );
  reports.set(vitestSuite, path.join(scratch, `${vitestSuite}.json`));

  const named = process.argv.slice(2);
  const unknown = named.filter((project) => !reports.has(project));
  if (unknown.length > 0) {
    stop(`no suite of ${unknown.join(", ")}: name some of ${[...reports.keys()].join(", ")}`, 2);
  }
  const suites = named.length > 0 ? [...new Set(named)] : [...reports.keys()];

  // Neither evidence nor a report of an earlier run may stand for this one.
  rmSync(evidence, { recursive: true, force: true });
  for (const suite of suites) rmSync(reports.get(suite), { force: true });

  const candidate = sourceName(scratch);
  const selection = named.length > 0 ? [`--projects=${suites.join(",")}`] : [];
  // Nx can restore the report of one run with the output of another run of the same inputs.
  const { passed, output } = await runSuites(["--skip-nx-cache", ...selection], {
    MARA_NPM_TEST_REPORT: reports.get(vitestSuite),
  });

  const missing = suites.filter((suite) => !existsSync(reports.get(suite)));
  if (missing.length > 0) stop(`no evidence: no report of ${missing.join(", ")}`);
  // Another run in this checkout can replace the report of a crate, whose path is fixed. nextest
  // prints the ID of its run, and the report holds it.
  const replaced = [];
  for (const suite of suites.filter((suite) => suite !== vitestSuite)) {
    const copy = path.join(scratch, `${suite}.xml`);
    copyFileSync(reports.get(suite), copy);
    reports.set(suite, copy);
    const id = /<testsuites [^>]*\buuid="([^"]+)"/.exec(readFileSync(copy, "utf8"))?.[1];
    if (id === undefined || !output.includes(id)) replaced.push(suite);
  }
  if (replaced.length > 0) {
    stop(`no evidence: another run replaced the report of ${replaced.join(", ")}; run again`);
  }

  capture(path.join(root, "scripts", "cached-souffle.sh"), ["native"]);
  const rows = path.join(scratch, "evidence");
  mkdirSync(rows);
  const write = (name, value) => writeFileSync(path.join(rows, name), `${JSON.stringify(value)}\n`);
  writeFileSync(path.join(rows, "metadata.json"), metadata);
  const read = (reporter, ...args) =>
    mara("results", "read", ...args, "--reporter", reporter, "--candidate", candidate);
  const junit = suites.filter((suite) => suite !== vitestSuite).map((suite) => reports.get(suite));
  const cases = [
    ...(junit.length > 0
      ? read("nextest", ...junit, "--cargo-metadata", path.join(rows, "metadata.json"))
      : []),
    ...(suites.includes(vitestSuite) ? read("vitest", reports.get(vitestSuite)) : []),
  ];
  write("cases.json", cases);

  // After a failed run a report can lack cases, as of an error that no Vitest test caught.
  const complete = passed && named.length === 0;
  const inputs = [
    ...["--input", `test_case=@${path.join(rows, "cases.json")}`],
    ...["--input", `candidate=${candidate}`],
    ...(complete ? ["--complete", "test_case"] : []),
  ];
  const results = rowsOf("view", "test-results", inputs);
  const execution = rowsOf("view", "test-execution", inputs);
  const unmatched = rowsOf("execute", "unmatched-cases", inputs);
  // Mara compared the cases with the files as they are now.
  if (sourceName(scratch) !== candidate) stop("no evidence: the source changed during the run");
  write("test-results.json", results);
  write("test-execution.json", execution);
  write("unmatched-cases.json", unmatched);
  write("run.json", { candidate, suites, passed, complete });
  rmSync(evidence, { recursive: true, force: true });
  renameSync(rows, evidence);

  const reported = new Set(cases.map((row) => row[2]));
  const listed = suites.flatMap((suite) => harnessCases[suite] ?? []);
  const problems = [
    ...(passed ? [] : ["a suite failed, so its report can lack cases"]),
    ...results
      .filter((row) => contradictions.includes(row[6]))
      .map(([, id, file, line, , , state]) => `${id}: ${state} ${file}:${line}`),
    ...unmatched
      .filter(([name]) => !listed.includes(name))
      .map(([name, state]) => `unmatched case: ${state} ${name}`),
    ...listed.filter((name) => !reported.has(name)).map((name) => `not reported: ${name}`),
  ];
  // A partial run leaves most linked tests `unavailable`, which the count below tells.
  const counted = ["pass", "unavailable", ...contradictions];
  const unproven = results.filter((row) => !counted.includes(row[6]));

  console.log(`\nTest evidence of ${candidate}`);
  console.log(
    complete ? "Suites: all of `pnpm run test`" : `PARTIAL evidence, only of ${suites.join(", ")}`,
  );
  console.log(`Cases: ${reported.size} from ${suites.length} reports`);
  console.log(`Linked tests (test-results): ${count(results.map((row) => row[6]))}`);
  for (const [, id, file, line, , , state] of unproven) {
    console.log(`  ${state} ${id} ${file}:${line}`);
  }
  console.log(
    `All tests (test-execution): ${count(execution.filter((row) => row[0] !== "").map((row) => row[7]))}`,
  );
  for (const row of execution.filter((row) => row[0] === "")) console.log(`  missing: ${row[8]}`);
  console.log(`Unmatched cases: ${unmatched.length}`);
  for (const [name, state] of unmatched) {
    console.log(`  ${state} ${name}${listed.includes(name) ? " (own test harness)" : ""}`);
  }
  console.log(`Rows: ${path.relative(root, evidence)}/`);
  for (const problem of problems) console.error(`test-evidence: ${problem}`);
  if (problems.length > 0) process.exitCode = 1;
}

mkdirSync(target, { recursive: true });
const scratch = mkdtempSync(path.join(target, "evidence-"));
process.on("exit", () => rmSync(scratch, { recursive: true, force: true }));
await main(scratch);
