#!/usr/bin/env node
// Runs the test suites and gives their reports to Mara as the evidence of one candidate, as
// docs/distribution.mara.md (Combine the local test reports) specifies.
//
//   test-evidence.mjs              every suite of `dev test` (`crates` and `mara-npm`)
//   test-evidence.mjs <suite>...   only these suites (`crates`, `mara-npm`, or crate names): partial evidence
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
const rustSuite = "crates";
const vitestSuite = "mara-npm";
const nextestReport = path.join(target, "nextest", "default", "junit.xml");

// Cases of a binary with a test harness of its own, which source declares nowhere as a test, by
// the crate that runs them. Each must be reported when its crate ran.
const harnessCases = { "mara-engine": ["mara-engine::diagnostic_memory diagnostic_memory"] };

// Files whose `verifies` markers stand on a check that no test runner reports, by the command that
// runs it. Their markers are `not_a_test`, which the summary shows as unproven by this run.
const standaloneChecks = {
  "reference/cli.mjs": "dev verify cli",
  "reference/blood.mjs": "dev verify blood",
  "reference/native.mjs": "dev verify native",
  "reference/predicates.mjs": "dev verify predicates",
  "reference/blood-cli.mjs": "dev verify blood-cli",
  "reference/mcp.mjs": "dev verify mcp",
  "reference/daemon.mjs": "dev verify daemon",
  "reference/json.mjs": "dev verify json",
  "reference/unicode.mjs": "dev verify unicode",
  "reference/markdown.mjs": "dev verify markdown",
  "reference/toml.mjs": "dev verify toml",
  "reference/digest.mjs": "dev verify digest",
  "reference/code.mjs": "dev verify code",
  "reference/cycles.mjs": "dev verify cycles",
  ".agents/skills/verify-writes/Writes.tla": "dev verify writes",
};

// States of a linked test that contradict its contract. `not_run`, `unavailable` and `skipped` are
// missing evidence, which the summary shows without failing.
const contradictions = ["fail", "error", "flaky", "ambiguous", "stale", "not_a_test"];

/** The command of the standalone check that a row of `test-results` stands for, if any. */
const standalone = ([, , file, , , , state]) =>
  state === "not_a_test" && Object.hasOwn(standaloneChecks, file)
    ? standaloneChecks[file]
    : undefined;

const env = { ...process.env };
// Another profile can leave out tests or write the JUnit report to another folder.
delete env.NEXTEST_PROFILE;
// The results of another build are no evidence of this checkout.
for (const name of ["MARA_BIN", "MARA_NODE_ADDON", "MARA_BROWSER_MODULE"]) delete env[name];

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
    // The binary of this checkout. Its daemon keeps the rows of a query for the next page, which
    // `--no-daemon` would evaluate again.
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

/** Runs a command and gives its status and output, which it also prints. */
async function runCommand(command, args, more = {}) {
  const child = spawn(command, args, {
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

/** Builds the native Soufflé binary, Node addon and browser module needed by `mara` host tests. */
function prepareHosts() {
  const run = (command, args) => execFileSync(command, args, { cwd: root, env, stdio: "inherit" });
  run(path.join(root, "souffle", "cached.sh"), ["native"]);
  run("cargo", ["build", "--locked", "-p", "mara-node"]);
  run(path.join(root, "souffle", "cached.sh"), ["wasm"]);
  run("cargo", [
    "build",
    "--locked",
    "--release",
    "-p",
    "mara-wasm",
    "--target",
    "wasm32-unknown-unknown",
  ]);
  run("node", [path.join(root, "packages", "mara-browser", "copy-module.mjs")]);
}

async function main(scratch) {
  const metadata = capture("cargo", ["metadata", "--format-version", "1", "--no-deps"]);
  const packages = JSON.parse(metadata).packages;
  const crates = packages.map((crate) => crate.name);
  const doctestCrates = new Set(
    packages
      .filter((pkg) => !pkg.targets || pkg.targets.some((target) => target.doctest))
      .map((pkg) => pkg.name),
  );
  const validSuites = new Set([rustSuite, vitestSuite, ...crates]);

  const named = process.argv.slice(2);
  const unknown = named.filter((suite) => !validSuites.has(suite));
  if (unknown.length > 0) {
    stop(`no suite of ${unknown.join(", ")}: name some of ${[...validSuites].join(", ")}`, 2);
  }
  const suites = named.length > 0 ? [...new Set(named)] : [rustSuite, vitestSuite];
  const runAllRust = suites.includes(rustSuite);
  const rustCrates = runAllRust ? [] : suites.filter((suite) => suite !== vitestSuite);
  const runRust = runAllRust || rustCrates.length > 0;
  const runVitest = suites.includes(vitestSuite);
  const rustLabel = runAllRust ? rustSuite : rustCrates.join(", ");
  const vitestReport = path.join(scratch, `${vitestSuite}.json`);

  // Neither evidence nor a report of an earlier run may stand for this one.
  rmSync(evidence, { recursive: true, force: true });
  if (runRust) rmSync(nextestReport, { force: true });

  const candidate = sourceName(scratch);
  if (crates.includes("mara") && (runAllRust || rustCrates.includes("mara"))) {
    prepareHosts();
  }

  let passed = true;
  let rustOutput = "";
  if (runRust) {
    const scope = runAllRust ? ["--workspace"] : rustCrates.flatMap((crate) => ["-p", crate]);
    const rust = await runCommand("cargo", [
      "nextest",
      "run",
      "--locked",
      "--no-tests",
      "pass",
      ...scope,
    ]);
    passed &&= rust.passed;
    rustOutput = rust.output;
    const docScope = runAllRust
      ? ["--workspace"]
      : rustCrates.filter((crate) => doctestCrates.has(crate)).flatMap((crate) => ["-p", crate]);
    if (docScope.length > 0) {
      const doctest = await runCommand("cargo", ["test", "--locked", ...docScope, "--doc"]);
      passed &&= doctest.passed;
    }
  }
  if (runVitest) {
    const vitest = await runCommand(
      "pnpm",
      ["exec", "vitest", "run", "--config", "packages/mara-npm/vitest.config.ts"],
      { MARA_NPM_TEST_REPORT: vitestReport },
    );
    passed &&= vitest.passed;
  }

  const missing = [
    ...(runRust && !existsSync(nextestReport) ? [rustLabel] : []),
    ...(runVitest && !existsSync(vitestReport) ? [vitestSuite] : []),
  ];
  if (missing.length > 0) stop(`no evidence: no report of ${missing.join(", ")}`);

  // Another run in this checkout can replace the nextest report, whose path is fixed. nextest
  // prints the ID of its run, and the report holds it.
  let junitCopy = null;
  if (runRust) {
    junitCopy = path.join(scratch, "nextest.xml");
    copyFileSync(nextestReport, junitCopy);
    const id = /<testsuites [^>]*\buuid="([^"]+)"/.exec(readFileSync(junitCopy, "utf8"))?.[1];
    if (id === undefined || !rustOutput.includes(id)) {
      stop(`no evidence: another run replaced the report of ${rustLabel}; run again`);
    }
  }

  capture(path.join(root, "souffle", "cached.sh"), ["native"]);
  const rows = path.join(scratch, "evidence");
  mkdirSync(rows);
  const write = (name, value) => writeFileSync(path.join(rows, name), `${JSON.stringify(value)}\n`);
  writeFileSync(path.join(rows, "metadata.json"), metadata);
  const read = (reporter, ...args) =>
    mara("results", "read", ...args, "--reporter", reporter, "--candidate", candidate);
  const cases = [
    ...(junitCopy !== null
      ? read("nextest", junitCopy, "--cargo-metadata", path.join(rows, "metadata.json"))
      : []),
    ...(runVitest ? read("vitest", vitestReport) : []),
  ];
  write("cases.json", cases);

  // After a failed run a report can lack cases, as of an error that no Vitest test caught.
  const complete = passed && named.length === 0;
  const inputs = [
    "--input",
    `test_case=@${path.join(rows, "cases.json")}`,
    "--input",
    `candidate=${candidate}`,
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
  const testedCrates = runAllRust ? crates : rustCrates;
  const listed = testedCrates.flatMap((crate) => harnessCases[crate] ?? []);
  const problems = [
    ...(passed ? [] : ["a suite failed, so its report can lack cases"]),
    ...results
      .filter((row) => contradictions.includes(row[6]) && !standalone(row))
      .map(([, id, file, line, , , state]) => `${id}: ${state} ${file}:${line}`),
    ...unmatched
      .filter(([name]) => !listed.includes(name))
      .map(([name, state]) => `unmatched case: ${state} ${name}`),
    ...listed.filter((name) => !reported.has(name)).map((name) => `not reported: ${name}`),
  ];
  // A partial run leaves most linked tests `unavailable`, which the count below tells.
  const counted = ["pass", "unavailable", ...contradictions];
  const unproven = results.filter((row) => !counted.includes(row[6]) || standalone(row));
  const reportCount = (runRust ? 1 : 0) + (runVitest ? 1 : 0);

  console.log(`\nTest evidence of ${candidate}`);
  console.log(
    complete ? "Suites: all of `dev test`" : `PARTIAL evidence, only of ${suites.join(", ")}`,
  );
  console.log(
    `Cases: ${reported.size} from ${reportCount} ${reportCount === 1 ? "report" : "reports"}`,
  );
  console.log(`Linked tests (test-results): ${count(results.map((row) => row[6]))}`);
  for (const row of unproven) {
    const [, id, file, line, , , state] = row;
    const command = standalone(row);
    console.log(`  ${state} ${id} ${file}:${line}${command ? ` (run \`${command}\`)` : ""}`);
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
