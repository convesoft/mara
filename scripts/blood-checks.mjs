// What scripts/blood-evidence.mjs decides from data alone: whether a report of `blood test` and the
// artifacts are of the source that Blood reads, what Mara's rows leave unproven, and which contracts that only
// Rust checked have a proven replacement. Each function returns the problems it finds.

/**
 * The artifacts that a full proof needs (ADR-PORT-REPORTS): the options that build each, its file,
 * and its place in an npm package.
 */
export const artifactKinds = {
  test: { options: ["--dev"], file: "mara" },
  release: { options: ["--release"], file: "mara", packaged: "bin/mara" },
  addon: {
    options: ["--release", "--emit", "cdylib"],
    file: "mara.node",
    packaged: "bin/mara.node",
  },
  browser: {
    options: ["--release", "--target", "wasm32-unknown-unknown", "--emit", "cdylib"],
    file: "mara.wasm",
    packaged: "browser/mara.wasm",
  },
};
export const artifactNames = Object.keys(artifactKinds);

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
 * What `blood --json test --list` says of a source, in a new store. `cones` maps each listed test
 * name to its reaching-cone hash when Blood reports one (Blood 0.0.26+ leaves `cone` empty during
 * plan-only `--list`, while `evaluated` still hashes the evaluated workspace and the test run still
 * populates every choice's `cone`).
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
 * Why `report` is no complete, uncached run of the source of `identity`, so that none of its cases
 * counts. Neither Blood's `head` nor its `generation` tells one source from another.
 */
export function reportFaults(report, identity) {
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
    else if (typeof choice.cone !== "string" || choice.cone === "")
      problems.push(`stale report: ${name} has no cone`);
    else if (cone !== "" && choice.cone !== cone)
      problems.push(`stale report: ${name} reached other source`);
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
  return problems;
}

/** Why `report` is no passing run of the source of `identity`. A failed one still has its cases. */
export function reportProblems(report, identity) {
  const failed = report.ok === true ? [] : [`Blood's run failed: ${report.failed ?? "?"} failed`];
  return [...reportFaults(report, identity), ...failed];
}

/** Why the `artifacts` of a run are not known to be of one evaluated source. */
export function sourceProblems(artifacts) {
  const all = Object.entries(artifacts);
  const digests = all.map(([name, { evaluated }]) => `${name} of ${evaluated}`);
  const unnamed = all.filter(
    ([, { evaluated }]) => typeof evaluated !== "string" || evaluated === "",
  );
  return [
    ...unnamed.map(([name]) => `Blood names no evaluated source of the artifact ${name}`),
    ...(new Set(all.map(([, { evaluated }]) => evaluated)).size > 1
      ? [`the artifacts are of different source: ${digests.join(", ")}`]
      : []),
  ];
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

/** The results of each case, by its name, in the rows of `mara results read`. */
const resultsOf = (rows) =>
  new Map(
    [...Map.groupBy(rows, ([, , name]) => name)].map(([name, all]) => [
      name,
      all
        .map(([, , , , result]) => result)
        .sort()
        .join(", "),
    ]),
  );

/** Why the report of a suite, as Mara's `rows`, has other cases than the `enabled` tests. */
export function suiteProblems(suite, enabled, rows) {
  const reported = resultsOf(rows);
  const expected = new Set(enabled);
  return [
    ...(expected.size === 0 ? [`the suite ${suite} has no test`] : []),
    ...enabled.filter((name) => !reported.has(name)).map((name) => `no result: ${suite}: ${name}`),
    ...[...reported.keys()]
      .filter((name) => !expected.has(name))
      .map((name) => `stale report: ${suite}: no test ${name}`),
  ];
}

const binaryOf = (name) => name.split(" ")[0];

/**
 * Which tests no suite runs. Every enabled test of the debug build must run in it. So must every
 * enabled test of the release build whose binary has a release run, or a test for that build alone.
 */
export function coverageProblems({ debug, release }, suites) {
  const ranIn = (isRelease) =>
    new Set(
      Object.values(suites)
        .filter((suite) => suite.release === isRelease)
        .flatMap(({ enabled }) => enabled),
    );
  const [ranDebug, ranRelease] = [ranIn(false), ranIn(true)];
  const inDebug = new Set(debug.enabled);
  const binaries = new Set(
    [...ranRelease, ...release.enabled.filter((name) => !inDebug.has(name))].map(binaryOf),
  );
  return [
    ...debug.enabled
      .filter((name) => !ranDebug.has(name))
      .map((name) => `no suite runs in the debug build: ${name}`),
    ...release.enabled
      .filter((name) => binaries.has(binaryOf(name)) && !ranRelease.has(name))
      .map((name) => `no suite runs in the release build: ${name}`),
  ];
}

// The settings that decide which tests run, and what their arithmetic and timings mean.
const cargoProfiles = {
  debug: { opt_level: "0", debug_assertions: true, overflow_checks: true },
  release: { opt_level: "3", debug_assertions: false, overflow_checks: false },
};

/** Why the test executables of Cargo's `messages` have other settings than their profile's own. */
export function profileProblems(messages, isRelease) {
  const profile = isRelease ? "release" : "debug";
  const tests = messages.filter(
    (message) => message.reason === "compiler-artifact" && message.profile.test,
  );
  if (tests.length === 0) return ["Cargo names no test executable"];
  return tests.flatMap(({ target, profile: actual }) =>
    Object.entries(cargoProfiles[profile])
      .filter(([key, expected]) => actual[key] !== expected)
      .map(
        ([key]) =>
          `wrong profile: Cargo builds ${target.name} for ${profile} with ` +
          `\`${key}\` ${JSON.stringify(actual[key])}`,
      ),
  );
}

const integrationTests = "crates/mara/tests/";

/**
 * The rows of `execution`, each of an integration test with `built`: whether a build has this very
 * declaration, and for a case, whether each build that ran it does. The compiler gives the file and
 * line of each test in the `places` of a build, and only the declaration on exactly that line is the
 * test: one that a macro makes elsewhere decides nothing about it, nor does one of another build. A
 * case whose test is elsewhere gets the state `misplaced`. Each of `builds` is the build of a suite,
 * with the cases that `ran` in it, or one of the lists of every test, in which none did.
 */
export function placedRows(execution, builds) {
  const all = builds.map(({ places, ran = [] }) => ({
    at: Map.groupBy(places, ({ path, line }) => `${path}:${line}`),
    ran: new Set(ran),
  }));
  return execution.map((row) => {
    if (!row.path.startsWith(integrationTests)) return row;
    const declared = `::${row.suite === "" ? "" : `${row.suite}::`}${row.test}`;
    const isIn = ({ at }) =>
      (at.get(`${row.path}:${row.line}`) ?? []).some(
        ({ name }) =>
          (row.name === "" || row.name === name) &&
          `::${name.slice(name.indexOf(" ") + 1)}`.endsWith(declared),
      );
    const own = all.filter(({ ran }) => ran.has(row.name));
    const built = row.name === "" ? all.some(isIn) : own.length > 0 && own.every(isIn);
    return { ...row, built, state: row.name === "" || built ? row.state : "misplaced" };
  });
}

/**
 * What Mara's rows leave unproven: a case without exactly one test, a Blood test that did not pass,
 * a case that did not pass, and source that Mara could not read. In a full proof, whose rows come
 * from `placedRows`, also a declared integration test that no build has, and one that proves a Mara
 * item of `links` and that no run started, as when each build ignores it.
 */
export function rowProblems({ execution, unmatched, ranBloodTests, complete, links = [] }) {
  const problems = unmatched.map(([name, state]) => `unmatched case: ${state} ${name}`);
  const place = ({ path, line, test }) => `${path}:${line} ${test}`;
  const linked = Map.groupBy(links, place);
  for (const row of execution) {
    const { path, line, name, state, missing } = row;
    if (path === "") {
      if (missing !== "test_case" || complete) problems.push(`Mara lacks ${missing}`);
      continue;
    }
    const isBlood = path.startsWith("blood/");
    if (complete && name === "" && path.startsWith(integrationTests)) {
      const ids = new Set((linked.get(place(row)) ?? []).map(({ id }) => id));
      if (!row.built) problems.push(`no build has the test: ${place(row)}`);
      else if (ids.size > 0) {
        problems.push(`no run has the test of ${[...ids].join(", ")}: ${place(row)}`);
      }
    }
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
  (/^crates\/[^/]+\/tests\//.test(path) && !path.startsWith(integrationTests));

// A binary with a test harness of its own, which source declares nowhere as a test.
const ownHarness = {
  key: "mara-engine::diagnostic_memory diagnostic_memory",
  path: "crates/mara-engine/tests/diagnostic_memory.rs",
};

const keyOf = ({ rust_suite, rust_test }) => `${rust_suite} ${rust_test}`;

/**
 * Compares the list of contracts that only Rust checked with the replacements that ran
 * (ADR-PORT-PROOF). A plan proves nothing. A contract is proven when each replacement named for it
 * passed, as the one test that Mara found for the case, and has a `verifies` marker for each Mara
 * item of the contract. `unreached` says of each nextest case that passed in a control why it proves
 * nothing, and `files` has the paths of the source.
 */
export function contractResults({ contracts, replacements, execution, links, unreached, files }) {
  const problems = [];
  const listed = new Map();
  for (const contract of contracts) {
    if (listed.has(keyOf(contract))) problems.push(`contract listed twice: ${keyOf(contract)}`);
    listed.set(keyOf(contract), contract);
  }
  const place = (path, test) => `${path} ${test}`;
  const declared = new Set(execution.map(({ path, test }) => place(path, test)));
  const hasHarness = files.has(ownHarness.path);
  const covered = new Set();
  for (const contract of contracts) {
    const at = place(contract.path, contract.rust_test.split("::").at(-1));
    covered.add(at);
    const isHarness = keyOf(contract) === ownHarness.key && contract.path === ownHarness.path;
    if (!declared.has(at) && !(isHarness && hasHarness)) {
      problems.push(`contract of no Rust test in source: ${keyOf(contract)}`);
    }
  }
  for (const { path, test } of execution) {
    if (isRustOnly(path) && !covered.has(place(path, test))) {
      problems.push(`Rust-only test without a contract: ${path} ${test}`);
      covered.add(place(path, test));
    }
  }

  if (hasHarness && !listed.has(ownHarness.key)) {
    problems.push(`Rust-only test without a contract: ${ownHarness.key}`);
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

  const inRunner = { blood: "blood/", nextest: integrationTests };
  const reasons = (contract, { runner, case: name }) => {
    const rows = execution.filter((row) => row.name === name && row.path !== "");
    if (rows.length === 0) return [`${name} did not run`];
    const [{ path, line, test, state }] = rows;
    if (rows.length > 1) return [`${name} fits several tests`];
    if (state !== "pass") return [`${name} is ${state}`];
    if (!path.startsWith(inRunner[runner] ?? "\0")) return [`${name} is no ${runner} test`];
    if (runner === "nextest" && unreached.has(name)) return [`${name} ${unreached.get(name)}`];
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
