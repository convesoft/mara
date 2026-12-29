// The nextest suites of scripts/blood-evidence.mjs: what they need in a new copy of the source, the
// cases that Cargo's builds hold, and the runs on the artifacts of the port.
//
// Cargo builds the tests of a suite once. nextest then starts these files without Cargo, after the
// `mara` that Cargo built with them is removed: no test can take an answer from it.

import fs from "node:fs";
import path from "node:path";
import { profileProblems } from "./blood-checks.mjs";
import { git, root, run, stop } from "./blood-process.mjs";
import { buildSubstitute } from "./blood-substitutes.mjs";

const selectors = {
  executable: "MARA_BIN",
  addon: "MARA_NODE_ADDON",
  browser: "MARA_BROWSER_MODULE",
};
const integrationTests = "crates/mara/tests";

const expressionOf = (suite, filter) => (filter ? `(${suite.filter}) & (${filter})` : suite.filter);
const isRelease = (suite) => suite.args.includes("--release");

/**
 * Runs Cargo so that it writes only below `checkout`, and so that its messages show every setting of
 * the compiler. These variables precede all configuration files, which can name another directory,
 * and flags or wrappers that Cargo's messages leave out.
 */
const cargo = (checkout, args) => {
  const target = path.join(checkout, "target");
  const env = {
    CARGO_TARGET_DIR: target,
    CARGO_BUILD_BUILD_DIR: target,
    CARGO_ENCODED_RUSTFLAGS: "",
    RUSTC_WRAPPER: "",
    RUSTC_WORKSPACE_WRAPPER: "",
  };
  return run("cargo", args, { cwd: checkout, env });
};

/**
 * The place in source of each test of a test binary, as the compiler recorded it, without the tests
 * whose name is not after a `fn` there, because a macro got the name and made the test.
 */
async function placesOf(checkout, id, file) {
  // libtest gives places only in the output that it calls unstable. rust-toolchain.toml pins it.
  const args = ["--list", "--format", "json", "-Zunstable-options"];
  const { stdout } = await run(file, args, { cwd: checkout, env: { RUSTC_BOOTSTRAP: "1" } });
  const events = stdout
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line));
  const lines = new Map();
  return events
    .filter(({ event }) => event === "discovered")
    .flatMap(({ name, source_path: source, start_line: line, start_col: column }) => {
      if (typeof source !== "string" || !Number.isInteger(line) || !Number.isInteger(column)) {
        stop(`no evidence: ${id} does not say where ${name} is`);
      }
      const full = path.resolve(checkout, source);
      if (!lines.has(full)) lines.set(full, fs.readFileSync(full, "utf8").split("\n"));
      const before = [...(lines.get(full)[line - 1] ?? "")].slice(0, column - 1).join("");
      if (!/\bfn\s+$/.test(before)) return [];
      return [{ name: `${id} ${name}`, path: path.relative(checkout, full), line }];
    });
}

/** The options of a suite that choose what runs, and not what Cargo builds. */
const runOptions = (args) => {
  const at = args.indexOf("--run-ignored");
  return at === -1 ? [] : args.slice(at, at + 2);
};
const buildOptions = (args) => {
  const chosen = runOptions(args);
  return args.filter((arg) => !chosen.includes(arg));
};

/**
 * Builds the tests that the Cargo options of `args` select. Gives the options with which nextest
 * uses these files, the places of the integration tests, and the executables built beside them.
 */
async function buildTests(checkout, args) {
  const options = buildOptions(args);
  const release = options.includes("--release");
  const command = ["nextest", "list", "--locked", "--list-type", "binaries-only", ...options];
  const formats = ["--message-format", "json", "--cargo-message-format", "json-render-diagnostics"];
  const { stdout } = await cargo(checkout, [...command, ...formats]);
  const messages = stdout
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line));
  const problems = profileProblems(messages, release);
  if (problems.length > 0) stop(`no evidence: ${problems.join("; ")}`);

  const built = messages.find((message) => message["rust-binaries"] !== undefined);
  if (built === undefined) stop("no evidence: nextest lists no binaries");
  const target = path.join("target", "blood-evidence-build");
  fs.mkdirSync(path.join(checkout, target), { recursive: true });
  const [binaries, metadata] = ["binaries.json", "metadata.json"].map((name) =>
    path.join(target, name),
  );
  fs.writeFileSync(path.join(checkout, binaries), JSON.stringify(built));
  const ofCargo = await cargo(checkout, ["metadata", "--format-version", "1", "--locked"]);
  fs.writeFileSync(path.join(checkout, metadata), ofCargo.stdout);

  const meta = built["rust-build-meta"];
  const tests = Object.values(built["rust-binaries"]).filter(({ kind }) => kind === "test");
  const places = await Promise.all(
    tests.map((test) => placesOf(checkout, test["binary-id"], test["binary-path"])),
  );
  return {
    options: ["--binaries-metadata", binaries, "--cargo-metadata", metadata],
    places: places.flat(),
    executables: Object.values(meta["non-test-binaries"])
      .flat()
      .filter(({ kind }) => kind === "bin-exe")
      .map((file) => path.join(meta["target-directory"], file.path)),
  };
}

/** Runs tests of a build on the files of `env`, and copies the report to `report`. */
async function runTests(checkout, build, { args, expression, env, report }) {
  const junit = path.join(checkout, "target", "nextest", "default", "junit.xml");
  fs.rmSync(junit, { force: true });
  const command = ["nextest", "run", "--no-fail-fast", ...build.options, ...args, "-E", expression];
  const { status } = await run("cargo", command, { cwd: checkout, env, statuses: null });
  if (!fs.existsSync(junit)) stop(`no evidence: no report of cargo ${command.join(" ")}`);
  fs.copyFileSync(junit, report);
  return { command: ["cargo", ...command], passed: status === 0 };
}

/** The tests of a build that run, by the names that Mara gives their cases. */
async function enabledTests(checkout, build, args) {
  const command = ["nextest", "list", "--message-format", "json", ...build.options, ...args];
  const { stdout } = await run("cargo", command, { cwd: checkout });
  return Object.entries(JSON.parse(stdout)["rust-suites"]).flatMap(([binary, { testcases }]) =>
    Object.entries(testcases)
      .filter(([, { "filter-match": match }]) => match.status === "matches")
      .map(([test]) => `${binary} ${test}`),
  );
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
    const { packages } = JSON.parse((await cargo(checkout, args)).stdout);
    const targets = packages.find(({ name }) => name === "mara")?.targets ?? [];
    hasTests = targets.some(({ kind }) => kind.includes("test"));
  }
  if (!hasTests) {
    if (files !== "") stop(`no evidence: Cargo builds no test of ${integrationTests}`);
    return { debug: { enabled: [], places: [] }, release: { enabled: [], places: [] } };
  }
  const list = async (args) => {
    const build = await buildTests(checkout, ["--package", "mara", ...args]);
    const every = ["--ignore-default-filter", "-E", "kind(test)"];
    return { enabled: await enabledTests(checkout, build, every), places: build.places };
  };
  return { debug: await list([]), release: await list(["--release"]) };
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

/** The environment that selects `needs`, each as the file that `fileOf` gives. */
const selected = (needs, fileOf) =>
  Object.fromEntries(needs.map((name) => [selectors[name] ?? selectors.executable, fileOf(name)]));

/** Builds a substitute for each of the `artifacts`, beside its own Soufflé, and gives the files. */
async function substitutesOf(checkout, artifacts, directory) {
  const files = {};
  for (const [name, { file }] of Object.entries(artifacts)) {
    const output = path.join(checkout, "target", "blood-substitutes", name, path.basename(file));
    const artifact = path.join(directory, file);
    await buildSubstitute(checkout, name, artifact, output);
    fs.copyFileSync(
      path.join(path.dirname(artifact), "souffle"),
      path.join(path.dirname(output), "souffle"),
    );
    files[name] = fs.realpathSync(output);
  }
  return files;
}

const exactly = (name) => {
  const [binary, test] = name.split(" ");
  return `(binary_id(=${binary}) & test(=${test}))`;
};

/**
 * Runs `suites` in `checkout` on the artifacts below `directory` and writes their reports there.
 * The tests of `credited` prove contracts, so two controls run them again: each suite without the
 * artifacts, and these tests on substitutes. One that passes then says nothing about the artifacts.
 * `everyTest` is what a full proof has to run, and `places` is where the tests of all builds are.
 */
export async function runSuites(checkout, suites, options) {
  const { artifacts, directory, filter, credited, full } = options;
  // A source can hold a link of this name, and then the builds and removals would follow it.
  if (fs.lstatSync(path.join(checkout, "target"), { throwIfNoEntry: false })) {
    stop("no evidence: the source holds `target`, where the run builds");
  }
  const results = {};
  const places = [];
  let substitutes = {};
  if (Object.keys(suites).length > 0) {
    await prepareSuites(checkout, Object.values(suites), artifacts, directory);
    if (credited.size > 0) substitutes = await substitutesOf(checkout, artifacts, directory);
  }
  const everyTest = full ? await listEveryTest(checkout) : undefined;
  for (const { places: found } of Object.values(everyTest ?? {})) places.push(...found);
  for (const [name, suite] of Object.entries(suites)) {
    const build = await buildTests(checkout, suite.args);
    places.push(...build.places);
    const args = runOptions(suite.args);
    const expression = expressionOf(suite, filter);
    const enabled = await enabledTests(checkout, build, [...args, "-E", expression]);
    for (const file of build.executables) fs.rmSync(file, { force: true });
    const start = async (file, fileOf, only = expression) => {
      const env = selected(suite.needs, fileOf);
      const report = path.join(directory, file);
      return {
        ...(await runTests(checkout, build, { args, expression: only, env, report })),
        report: file,
      };
    };
    const artifact = (need) => fs.realpathSync(path.join(directory, artifacts[need].file));
    results[name] = {
      ...(await start(`${name}.xml`, artifact)),
      enabled,
      release: isRelease(suite),
      controls: [],
    };
    if (credited.size === 0) continue;
    const { controls } = results[name];
    const absent = await start(`${name}-control.xml`, (need) =>
      path.join(directory, "absent", need),
    );
    controls.push({ kind: "absent", report: absent.report, enabled });
    const named = enabled.filter((test) => credited.has(test));
    if (named.length === 0) continue;
    const substituted = await start(
      `${name}-substitute.xml`,
      (need) => substitutes[need],
      `(${expression}) & (${named.map(exactly).join(" | ")})`,
    );
    controls.push({ kind: "substitute", report: substituted.report, enabled: named });
  }
  return { results, everyTest, places };
}
