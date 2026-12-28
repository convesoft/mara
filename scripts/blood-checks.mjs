// What scripts/blood-evidence.mjs decides from data alone: whether a report of `blood test` is of
// the source that Blood reads now, what Mara's rows leave unproven, and which contracts that only
// Rust checked have a proven replacement. Each function returns the problems it finds.

/** The artifacts that a full proof needs (ADR-PORT-REPORTS). */
export const artifactNames = ["test", "release", "addon", "browser"];

// How a run that proves contracts tests: the native development build of every test, each with all
// its cases and no chosen input.
const testProfile = {
  listing: false,
  scope: "Workspace",
  source: "Default",
  search_seconds: 0,
  replay: "",
  requested_engine: "auto",
  release: false,
  guard: "off",
  sanitizer: "none",
  trace: false,
};

/**
 * What `blood --json test --list` says of a source, in a new store. `cones` has a hash of all that
 * a test reaches, by the name of the test.
 */
export function identityOf(listing) {
  if (listing.listing !== true || listing.ok !== true) {
    const why = (listing.refusals ?? []).map(({ name, why }) => `${name}: ${why}`).join("; ");
    throw new Error(`Blood lists no tests: ${why || "it gave no reason"}`);
  }
  for (const key of ["evaluated", "compiler_hash", "target"]) {
    if (typeof listing[key] !== "string" || listing[key] === "") {
      throw new Error(`Blood's list of tests has no \`${key}\``);
    }
  }
  return {
    evaluated: listing.evaluated,
    compiler_hash: listing.compiler_hash,
    target: listing.target,
    cones: Object.fromEntries(listing.choices.map(({ name, cone }) => [name, cone])),
    excluded: listing.exclusions.map(({ name }) => name).sort(),
  };
}

/**
 * Why `report` is no complete, uncached run of the source of `identity`. Neither Blood's `head` nor
 * its `generation` tells one source from another.
 */
export function reportProblems(report, identity) {
  const problems = [];
  for (const [key, expected] of Object.entries(testProfile)) {
    if (report[key] !== expected) {
      problems.push(`wrong profile: \`${key}\` is ${JSON.stringify(report[key])}`);
    }
  }
  for (const { name, why } of report.refusals ?? []) {
    problems.push(`Blood refused ${name}: ${String(why).split("\n")[0]}`);
  }
  for (const key of ["evaluated", "compiler_hash", "target"]) {
    if (report[key] !== identity[key]) {
      problems.push(
        `stale report: \`${key}\` is ${report[key]}, and this source has ${identity[key]}`,
      );
    }
  }
  const choices = report.choices ?? [];
  const reported = new Map(choices.map((choice) => [choice.name, choice]));
  if (reported.size !== choices.length) problems.push("the report names a test twice");
  for (const [name, cone] of Object.entries(identity.cones)) {
    const choice = reported.get(name);
    if (choice === undefined) problems.push(`no result: ${name}`);
    else if (choice.cone !== cone) problems.push(`stale report: ${name} reached other source`);
  }
  for (const { name, cached } of choices) {
    if (!Object.hasOwn(identity.cones, name)) problems.push(`stale report: no test ${name}`);
    if (cached) problems.push(`cached verdict: ${name}`);
  }
  const excluded = (report.exclusions ?? []).map(({ name }) => name).sort();
  if (excluded.join("\n") !== identity.excluded.join("\n")) {
    problems.push("stale report: Blood now skips other tests");
  }
  if (choices.length === 0) problems.push("the report has no test");
  if (report.ok !== true) problems.push(`Blood's run failed: ${report.failed ?? "?"} failed`);
  return problems;
}

/** The rows of Mara's views for one candidate, by their columns. */
export const executionOf = ([path, line, suite, test, , , name, state, missing]) => ({
  path,
  line,
  suite,
  test,
  name,
  state,
  missing,
});
export const linkOf = ([, id, path, line, test, name, state]) => ({
  id,
  path,
  line,
  test,
  name,
  state,
});

/**
 * What Mara's rows leave unproven: a case without exactly one test, a Blood test that did not pass,
 * a case that did not pass, and source that Mara could not read.
 */
export function rowProblems({ execution, unmatched, ranBloodTests, complete }) {
  const problems = unmatched.map(([name, state]) => `unmatched case: ${state} ${name}`);
  for (const { path, line, name, state, missing } of execution) {
    if (path === "") {
      if (missing !== "test_case" || complete) problems.push(`Mara lacks ${missing}`);
      continue;
    }
    const isBlood = path.startsWith("blood/");
    if (state === "pass" || (name === "" && !(isBlood && ranBloodTests))) continue;
    // A partial run says what it skipped. Only a full proof needs it.
    if (state === "skipped" && !complete) continue;
    problems.push(`${state}: ${path}:${line}${name === "" ? "" : ` ${name}`}`);
  }
  return problems;
}

/** The rows of a tab-separated file with exactly `columns` in its first line. */
export function readTable(text, file, columns) {
  const [header, ...lines] = text.split("\n");
  if (header !== columns.join("\t")) throw new Error(`${file}: the columns are not ${columns}`);
  if (lines.pop() !== "") throw new Error(`${file}: the last line has no end`);
  return lines.map((line, index) => {
    const values = line.split("\t");
    if (values.length !== columns.length || values.includes("")) {
      throw new Error(`${file}:${index + 2}: needs ${columns.length} values`);
    }
    return Object.fromEntries(columns.map((column, at) => [column, values[at]]));
  });
}

export const contractColumns = [
  "issue",
  "mara_ids",
  "rust_suite",
  "rust_test",
  "path",
  "contract",
  "planned_check",
];
export const replacementColumns = ["rust_suite", "rust_test", "runner", "case"];

// The files whose Rust tests never start the executable that `MARA_BIN` names.
const isRustOnly = (path) =>
  /^crates\/[^/]+\/src\//.test(path) ||
  (/^crates\/[^/]+\/tests\//.test(path) && !path.startsWith("crates/mara/tests/"));

// A binary with a test harness of its own, which source declares nowhere as a test.
const ownHarness = "mara-engine::diagnostic_memory diagnostic_memory";

const keyOf = ({ rust_suite, rust_test }) => `${rust_suite} ${rust_test}`;

/**
 * Compares the list of contracts that only Rust checked with the replacements that ran
 * (ADR-PORT-PROOF). A plan proves nothing. A contract is proven when each replacement named for it
 * passed, as the one test that Mara found for the case, and has a `verifies` marker for each Mara
 * item of the contract. `unreached` holds the nextest cases that also passed without the artifacts.
 */
export function contractResults({ contracts, replacements, execution, links, unreached }) {
  const problems = [];
  const listed = new Map();
  for (const contract of contracts) {
    if (listed.has(keyOf(contract))) problems.push(`contract listed twice: ${keyOf(contract)}`);
    listed.set(keyOf(contract), contract);
  }
  const place = (path, test) => `${path} ${test}`;
  const declared = new Set(execution.map(({ path, test }) => place(path, test)));
  const covered = new Set();
  for (const contract of contracts) {
    const at = place(contract.path, contract.rust_test.split("::").at(-1));
    covered.add(at);
    if (!declared.has(at) && keyOf(contract) !== ownHarness) {
      problems.push(`contract of no Rust test in source: ${keyOf(contract)}`);
    }
  }
  for (const { path, test } of execution) {
    if (isRustOnly(path) && !covered.has(place(path, test))) {
      problems.push(`Rust-only test without a contract: ${path} ${test}`);
      covered.add(place(path, test));
    }
  }

  const checks = Map.groupBy(replacements, keyOf);
  const used = new Set();
  for (const replacement of replacements) {
    const { runner } = replacement;
    const line = [keyOf(replacement), runner, replacement.case].join(" ");
    if (used.has(line)) problems.push(`replacement listed twice: ${line}`);
    used.add(line);
    if (!listed.has(keyOf(replacement))) problems.push(`replacement of no contract: ${line}`);
    if (runner !== "blood" && runner !== "nextest") problems.push(`unknown runner: ${line}`);
  }

  const inRunner = { blood: "blood/", nextest: "crates/mara/tests/" };
  const reasons = (contract, { runner, case: name }) => {
    const rows = execution.filter((row) => row.name === name && row.path !== "");
    if (rows.length === 0) return [`${name} did not run`];
    const [{ path, line, test, state }] = rows;
    if (rows.length > 1) return [`${name} fits several tests`];
    if (state !== "pass") return [`${name} is ${state}`];
    if (!path.startsWith(inRunner[runner] ?? "\0")) return [`${name} is no ${runner} test`];
    if (runner === "nextest" && unreached.has(name)) return [`${name} does not run the artifact`];
    const linked = new Set(
      links
        .filter((row) => row.path === path && row.line === line && row.test === test)
        .filter((row) => row.name === name && row.state === "pass")
        .map(({ id }) => id),
    );
    return contract.mara_ids
      .split(",")
      .filter((id) => !linked.has(id))
      .map((id) => `${name} has no marker for ${id}`);
  };
  const results = contracts.map((contract) => {
    const named = checks.get(keyOf(contract)) ?? [];
    const why =
      named.length === 0
        ? ["no replacement ran"]
        : named.flatMap((replacement) => reasons(contract, replacement));
    return { contract: keyOf(contract), issue: contract.issue, proven: why.length === 0, why };
  });
  return { problems, results };
}
