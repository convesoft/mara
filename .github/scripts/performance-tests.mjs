// Compare the tests of the binary mara::performance in the builds of a full CI run. The Release
// job runs those that the optimized build has, and the Native jobs only those that it lacks.
//
//   performance-tests.mjs report <list>
//     Print the report of one job as a step output. <list> is what `cargo nextest list
//     --message-format json` prints for the arguments of the job's tests.
//   performance-tests.mjs compare
//     Read the `needs` of a required check from NEEDS, as JSON, and fail unless exactly one job
//     runs each test.
//
// A report holds every test of the binary in the job's build, each name in one of three arrays:
//   {"runs": [...], "leaves": [...], "ignored": [...]}
// `runs` are the tests that the job runs, `ignored` those with #[ignore] in this build, and
// `leaves` those that a filter or the partition gives to another job.

import fs from "node:fs";

const binary = "mara::performance";
// The nightly run measures these from the optimized build (.github/workflows/performance.yml).
const nightly = /_growth_per_doubling$/;

function report(list) {
  const suite = list["rust-suites"]?.[binary];
  // nextest does not list the tests of a binary that the filter leaves out as a whole.
  if (suite?.status !== "listed") throw new Error(`the list has no tests of ${binary}`);
  const tests = { runs: [], leaves: [], ignored: [] };
  for (const [name, test] of Object.entries(suite.testcases)) {
    const { status } = test["filter-match"];
    if (status !== "matches" && status !== "mismatch")
      throw new Error(`${name} has the unknown status ${status}`);
    const kind = status === "matches" ? "runs" : test.ignored ? "ignored" : "leaves";
    tests[kind].push(name);
  }
  if (tests.runs.length + tests.leaves.length === 0)
    throw new Error(`the list has no test of ${binary} that a job can run`);
  return tests;
}

// The report of a job, whose output is empty when its tests did not run to the end.
function parse(job, text) {
  if (!text) throw new Error(`${job} reports no tests`);
  const tests = JSON.parse(text);
  for (const kind of ["runs", "leaves", "ignored"])
    if (!Array.isArray(tests[kind])) throw new Error(`the report of ${job} has no list "${kind}"`);
  if (tests.runs.length + tests.leaves.length === 0)
    throw new Error(`the report of ${job} is empty`);
  return tests;
}

// The problems of a run, none when each test runs in one job.
function compare(needs) {
  const jobs = Object.entries(needs);
  // Each job works out the scope of the run for itself.
  const scopes = new Set(jobs.map(([, { outputs }]) => outputs?.scope || "none"));
  if (scopes.size !== 1 || scopes.has("none"))
    return [`the jobs report no common scope: ${[...scopes].join(", ") || "no job"}`];
  // On any other run no job leaves a performance test to another one.
  const [scope] = scopes;
  if (scope !== "full") {
    console.log(`A run of scope ${scope} does not split the performance tests between its jobs.`);
    return [];
  }

  // Each job states its suite, so that no name decides which jobs owe a report. Hosts owes none.
  const reports = { native: [], release: [] };
  for (const [job, { outputs }] of jobs) {
    const { suite } = outputs;
    if (Object.hasOwn(reports, suite))
      reports[suite].push({ job, ...parse(job, outputs.performance) });
    else if (suite !== "hosts") throw new Error(`${job} states the unknown suite "${suite ?? ""}"`);
  }
  for (const [suite, { length }] of Object.entries(reports))
    if (length === 0) throw new Error(`no ${suite} job reports its tests`);

  const all = [...reports.native, ...reports.release];
  const names = new Set(
    all.flatMap(({ runs, leaves, ignored }) => [...runs, ...leaves, ...ignored]),
  );
  const problems = [];
  let run = 0;
  for (const name of [...names].toSorted()) {
    const runners = all.filter(({ runs }) => runs.includes(name)).map(({ job }) => job);
    if (runners.length === 1) run += 1;
    else if (runners.length > 1) problems.push(`${name} runs in ${runners.join(" and ")}`);
    else if (
      all.some(({ leaves }) => leaves.includes(name)) &&
      !(nightly.test(name) && reports.release.some(({ leaves }) => leaves.includes(name)))
    )
      problems.push(`${name} runs in no job`);
  }
  console.log(`${run} of the ${names.size} tests of ${binary} run in exactly one job.`);
  return problems;
}

const [mode, file] = process.argv.slice(2);
if (mode === "report") {
  const tests = report(JSON.parse(fs.readFileSync(file, "utf8")));
  console.log(`performance=${JSON.stringify(tests)}`);
} else if (mode === "compare") {
  const problems = compare(JSON.parse(process.env.NEEDS));
  for (const problem of problems) console.error(problem);
  if (problems.length > 0) {
    console.error(
      `Each test of ${binary} must run in one job. The filter of the step "Native tests" in ` +
        ".github/workflows/checks.yml selects those that the optimized build lacks.",
    );
    process.exitCode = 1;
  }
} else {
  throw new Error("usage: performance-tests.mjs report <list> | compare");
}
