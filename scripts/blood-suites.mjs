// The nextest suites of scripts/blood-evidence.mjs: what they need in a new copy of the source, the
// cases that Cargo's builds hold, and the runs on the artifacts of the port.
//
// Cargo builds the tests of a suite once. nextest then starts these files without Cargo, after the
// `mara` that Cargo built with them is removed: no test can take an answer from it.
//
// The settings of a suite name no option of Cargo or nextest. The arguments are all written here.

import fs from "node:fs";
import path from "node:path";
import { profileProblems } from "./blood-checks.mjs";
import { git, ownFile, run, stop } from "./blood-process.mjs";
import { buildSubstitute } from "./blood-substitutes.mjs";

const selectors = {
  executable: "MARA_BIN",
  addon: "MARA_NODE_ADDON",
  browser: "MARA_BROWSER_MODULE",
};
const integrationTests = "crates/mara/tests";

// In parentheses, no filter reads as an option.
const expressionOf = ({ filter }, only) =>
  [filter, only]
    .filter((each) => each !== undefined)
    .map((each) => `(${each})`)
    .join(" & ");
// The tests ask their own build whether the executable has hooks, so it has the same profile.
const isRelease = ({ needs }) => needs.includes("release");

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

/**
 * Builds the tests of `mara` in the release or the debug profile. Gives the options with which
 * nextest uses these files, the places of the integration tests, and the executables built beside
 * them.
 */
async function buildTests(cargo, checkout, release) {
  const manifest = ["--manifest-path", path.join(checkout, "Cargo.toml"), "--locked"];
  const command = ["list", ...manifest, "--list-type", "binaries-only", "--package", "mara"];
  if (release) command.push("--release");
  const formats = ["--message-format", "json", "--cargo-message-format", "json-render-diagnostics"];
  const { stdout } = await cargo.build([...command, ...formats]);
  const messages = stdout
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line));
  const problems = profileProblems(messages, release);
  if (problems.length > 0) stop(`no evidence: ${problems.join("; ")}`);

  const built = messages.find((message) => message["rust-binaries"] !== undefined);
  if (built === undefined) stop("no evidence: nextest lists no binaries");
  const [binaries, metadata] = ["binaries.json", "metadata.json"].map((name) =>
    path.join(cargo.directory, name),
  );
  fs.writeFileSync(binaries, JSON.stringify(built));
  fs.writeFileSync(metadata, await cargo.metadata(checkout));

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
async function runTests(cargo, build, { args, expression, env, report }) {
  fs.rmSync(cargo.report, { force: true });
  const command = ["run", "--no-fail-fast", ...build.options, ...args, "-E", expression];
  const { status } = await cargo.start(command, { env, statuses: null });
  if (!fs.existsSync(cargo.report)) stop(`no evidence: no report of nextest ${command.join(" ")}`);
  fs.copyFileSync(cargo.report, report);
  // The directory of a run is gone after it.
  const written = command.map((each) => each.replace(cargo.directory, "<run>"));
  return { command: ["cargo-nextest", "nextest", ...written], passed: status === 0 };
}

/** The tests of a build that run, by the names that Mara gives their cases. */
async function enabledTests(cargo, build, args) {
  const command = ["list", "--message-format", "json", ...build.options, ...args];
  const { stdout } = await cargo.start(command);
  return Object.entries(JSON.parse(stdout)["rust-suites"]).flatMap(([binary, { testcases }]) =>
    Object.entries(testcases)
      .filter(([, { "filter-match": match }]) => match.status === "matches")
      .map(([test]) => `${binary} ${test}`),
  );
}

/**
 * Every integration test of `mara` in the debug and the release build, whatever the suites select, or
 * none when the source has no such test. Without `cargo`, it has no package.
 */
async function listEveryTest(cargo, checkout) {
  const files = await git(checkout, ["ls-files", "--", `${integrationTests}/*.rs`]);
  let hasTests = false;
  if (cargo !== undefined) {
    const { packages } = JSON.parse(await cargo.metadata(checkout, "--no-deps"));
    const targets = packages.find(({ name }) => name === "mara")?.targets ?? [];
    hasTests = targets.some(({ kind }) => kind.includes("test"));
  }
  if (!hasTests) {
    if (files !== "") stop(`no evidence: Cargo builds no test of ${integrationTests}`);
    return { debug: { enabled: [], places: [] }, release: { enabled: [], places: [] } };
  }
  const list = async (release) => {
    const build = await buildTests(cargo, checkout, release);
    const every = await enabledTests(cargo, build, ["-E", "kind(test)"]);
    return { enabled: every, places: build.places };
  };
  return { debug: await list(false), release: await list(true) };
}

const souffleScript = (checkout) => path.join(checkout, "souffle", "cached.sh");

/** Puts the native Soufflé, which tests of Blood start too, below `target` of a new copy. */
export const prepareSouffle = (checkout) =>
  run(souffleScript(checkout), ["native"], { cwd: checkout });

/** What the suites need in a new copy: Soufflé and the Node packages. */
async function prepareSuites(checkout, suites, artifacts, directory) {
  await prepareSouffle(checkout);
  for (const { file } of Object.values(artifacts)) {
    fs.copyFileSync(
      path.join(checkout, "target", "souffle-2.5", "souffle"),
      path.join(directory, path.dirname(file), "souffle"),
    );
  }
  if (!suites.some(({ needs }) => needs.includes("addon") || needs.includes("browser"))) return;
  await run("pnpm", ["install", "--frozen-lockfile", "--prefer-offline"], { cwd: checkout });
  await run(souffleScript(checkout), ["wasm"], { cwd: checkout });
  // As packages/mara-browser/copy-module.mjs, but without the module of the Rust build: a test that
  // does not take the one of MARA_BROWSER_MODULE has none.
  const browser = path.join("packages", "mara-browser");
  for (const file of [
    path.join(checkout, "packages", "mara-npm", "lib", "operations.d.ts"),
    path.join(checkout, "target", "souffle-2.5-wasm", "souffle.js"),
    path.join(checkout, "target", "souffle-2.5-wasm", "souffle.wasm"),
  ]) {
    fs.copyFileSync(file, ownFile(checkout, path.join(browser, path.basename(file))));
  }
}

/** The environment that selects `needs`, each as the file that `fileOf` gives. */
const selected = (needs, fileOf) =>
  Object.fromEntries(needs.map((name) => [selectors[name] ?? selectors.executable, fileOf(name)]));

/** Builds a substitute for each of the `artifacts`, beside its own Soufflé, and gives the files. */
async function substitutesOf(cargo, checkout, artifacts, directory) {
  const files = {};
  for (const [name, { file }] of Object.entries(artifacts)) {
    const output = path.join(cargo.directory, "substitutes", name, path.basename(file));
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
 * Runs `suites` with `cargo` in `checkout` on the artifacts below `directory` and writes their reports there.
 * The tests of `credited` prove contracts, so two controls run them again: each suite without the
 * artifacts, and these tests on substitutes. One that passes then says nothing about the artifacts.
 * `everyTest` is what a full proof has to run. Each result and each of its lists has the `places` of
 * the tests in its own build.
 */
export async function runSuites(checkout, suites, options) {
  const { cargo, artifacts, directory, filter, credited, full } = options;
  const results = {};
  let substitutes = {};
  if (Object.keys(suites).length > 0) {
    await prepareSuites(checkout, Object.values(suites), artifacts, directory);
    if (credited.size > 0) substitutes = await substitutesOf(cargo, checkout, artifacts, directory);
  }
  const everyTest = full ? await listEveryTest(cargo, checkout) : undefined;
  for (const [name, suite] of Object.entries(suites)) {
    const build = await buildTests(cargo, checkout, isRelease(suite));
    const args = suite.ignored === undefined ? [] : ["--run-ignored", suite.ignored];
    const expression = expressionOf(suite, filter);
    const enabled = await enabledTests(cargo, build, [...args, "-E", expression]);
    for (const file of build.executables) fs.rmSync(ownFile(checkout, file), { force: true });
    const start = async (file, fileOf, only = expression) => {
      const env = selected(suite.needs, fileOf);
      const report = path.join(directory, file);
      return {
        ...(await runTests(cargo, build, { args, expression: only, env, report })),
        report: file,
      };
    };
    const artifact = (need) => fs.realpathSync(path.join(directory, artifacts[need].file));
    results[name] = {
      ...(await start(`${name}.xml`, artifact)),
      enabled,
      places: build.places,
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
  return { results, everyTest };
}
