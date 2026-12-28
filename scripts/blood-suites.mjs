// The nextest suites of scripts/blood-evidence.mjs: what they need in a new copy of the source, the
// cases that Cargo's builds hold, and the runs on the artifacts of the port.

import fs from "node:fs";
import path from "node:path";
import { git, root, run, stop } from "./blood-process.mjs";

const selectors = {
  executable: "MARA_BIN",
  addon: "MARA_NODE_ADDON",
  browser: "MARA_BROWSER_MODULE",
};
const integrationTests = "crates/mara/tests";

const expressionOf = (suite, filter) => (filter ? `(${suite.filter}) & (${filter})` : suite.filter);
const isRelease = (suite) => suite.args.includes("--release");

/** Runs one nextest suite on the files of `env`, and copies its report to `report`. */
async function runSuite(checkout, suite, { env, filter, report }) {
  const junit = path.join(checkout, "target", "nextest", "default", "junit.xml");
  fs.rmSync(junit, { force: true });
  const expression = expressionOf(suite, filter);
  const args = ["nextest", "run", "--locked", "--no-fail-fast", ...suite.args, "-E", expression];
  const { status } = await run("cargo", args, { cwd: checkout, env, statuses: null });
  if (!fs.existsSync(junit)) stop(`no evidence: no report of cargo ${args.join(" ")}`);
  fs.copyFileSync(junit, report);
  return { command: ["cargo", ...args], passed: status === 0 };
}

/** The tests of a build by the names that Mara gives their cases: `enabled` runs, `all` exists. */
async function listTests(checkout, args) {
  const command = ["nextest", "list", "--locked", "--message-format", "json", ...args];
  const { stdout } = await run("cargo", command, { cwd: checkout });
  const enabled = [];
  const all = [];
  for (const [binary, { testcases }] of Object.entries(JSON.parse(stdout)["rust-suites"])) {
    for (const [test, { ignored, "filter-match": match }] of Object.entries(testcases)) {
      const name = `${binary} ${test}`;
      all.push(name);
      if (!ignored && match.status === "matches") enabled.push(name);
    }
  }
  return { enabled, all };
}

/**
 * Every integration test of `mara` in the debug and the release build, whatever the suites and
 * nextest's configuration select, or none when the source has no such test.
 */
async function listEveryTest(checkout) {
  const files = await git(checkout, ["ls-files", "--", `${integrationTests}/*.rs`]);
  let hasTests = false;
  if (fs.existsSync(path.join(checkout, "Cargo.toml"))) {
    const args = ["metadata", "--format-version", "1", "--no-deps", "--locked"];
    const { packages } = JSON.parse((await run("cargo", args, { cwd: checkout })).stdout);
    const targets = packages.find(({ name }) => name === "mara")?.targets ?? [];
    hasTests = targets.some(({ kind }) => kind.includes("test"));
  }
  if (!hasTests) {
    if (files !== "") stop(`no evidence: Cargo builds no test of ${integrationTests}`);
    return { debug: { enabled: [], all: [] }, release: { enabled: [], all: [] } };
  }
  const every = ["--package", "mara", "--ignore-default-filter", "-E", "kind(test)"];
  return {
    debug: await listTests(checkout, every),
    release: await listTests(checkout, ["--release", ...every]),
  };
}

/** What the suites need in a new copy: compiled dependencies, Soufflé and the Node packages. */
async function prepareSuites(checkout, suites, artifacts, directory) {
  const builds = path.join(root, "target", "debug", "build");
  if (fs.existsSync(builds)) {
    const crates = new Set(fs.readdirSync(path.join(root, "crates")));
    const copy = path.join(checkout, "target", "debug", "build");
    fs.mkdirSync(copy, { recursive: true });
    for (const name of fs.readdirSync(builds).filter((name) => !crates.has(name))) {
      await run("cp", ["-a", "--reflink=auto", path.join(builds, name), copy]);
    }
  }
  const souffle = path.join(checkout, "souffle", "cached.sh");
  await run(souffle, ["native"], { cwd: checkout });
  for (const { file } of Object.values(artifacts)) {
    fs.copyFileSync(
      path.join(checkout, "target", "souffle-2.5", "souffle"),
      path.join(directory, path.dirname(file), "souffle"),
    );
  }
  if (!suites.some(({ needs }) => needs.includes("addon") || needs.includes("browser"))) return;
  await run("pnpm", ["install", "--frozen-lockfile", "--prefer-offline"], { cwd: checkout });
  await run(souffle, ["wasm"], { cwd: checkout });
  // As packages/mara-browser/copy-module.mjs, but without the module of the Rust build: a test that
  // does not take the one of MARA_BROWSER_MODULE has none.
  const browser = path.join(checkout, "packages", "mara-browser");
  for (const file of [
    path.join(checkout, "packages", "mara-npm", "lib", "operations.d.ts"),
    path.join(checkout, "target", "souffle-2.5-wasm", "souffle.js"),
    path.join(checkout, "target", "souffle-2.5-wasm", "souffle.wasm"),
  ]) {
    fs.copyFileSync(file, path.join(browser, path.basename(file)));
  }
}

/** The environment that selects `needs`, or files that do not exist. */
function selected(needs, artifacts, directory, absent = false) {
  const variable = (name) => selectors[name] ?? selectors.executable;
  return Object.fromEntries(
    needs.map((name) => [
      variable(name),
      absent
        ? path.join(directory, "absent", name)
        : fs.realpathSync(path.join(directory, artifacts[name].file)),
    ]),
  );
}

/**
 * Runs `suites` in `checkout` on the artifacts below `directory` and writes their reports to
 * `reports`. `withControls` runs each again without the artifacts, because a test that passes then
 * says nothing about them. `everyTest` is what a full proof has to run.
 */
export async function runSuites(checkout, suites, options) {
  const { artifacts, directory, reports, filter, withControls, full } = options;
  const results = {};
  if (Object.keys(suites).length > 0) {
    await prepareSuites(checkout, Object.values(suites), artifacts, directory);
  }
  const everyTest = full ? await listEveryTest(checkout) : undefined;
  for (const [name, suite] of Object.entries(suites)) {
    const { enabled } = await listTests(checkout, [
      ...suite.args,
      "-E",
      expressionOf(suite, filter),
    ]);
    const start = (file, absent) =>
      runSuite(checkout, suite, {
        env: selected(suite.needs, artifacts, directory, absent),
        filter,
        report: path.join(reports, file),
      });
    const report = `${name}.xml`;
    results[name] = { ...(await start(report, false)), report, enabled, release: isRelease(suite) };
    if (withControls) {
      const control = `${name}-control.xml`;
      await start(control, true);
      results[name].control = control;
    }
  }
  return { results, everyTest };
}
