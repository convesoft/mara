#!/usr/bin/env node
// Runs the Blood port's tests and builds in a disposable copy of this checkout's source, and keeps
// their reports with what they ran, as ADR-PORT-REPORTS in docs/distribution.mara.md decides.
//
//   blood-evidence.mjs                the full proof, which needs a clean Git tree and every part
//   blood-evidence.mjs <part>...      only these parts: partial evidence
//   blood-evidence.mjs check [<dir>]  whether saved evidence is of the source that is here now
//
// Parts: `tests` (the tests of the Blood packages), the artifacts `test`, `release`, `addon` and
// `browser`, and `suite:<name>`, a nextest suite of reference/blood-evidence.json that starts them.
//
//   --mara <file>             the `mara` that reads the reports, instead of the one on PATH
//   --artifact <name>=<file>  refuse the run unless this file has the bytes of the artifact it built
//   --package <tarball>       refuse the run unless this npm package holds the artifacts it built
//   --filter <expression>     only these nextest cases of the suites (partial evidence only)
//
// Each run has a new Blood store for its new copy. A store belongs to the checkout that made it: used
// from another one, Blood reads the source of the first, and only a warning tells.
//
// It writes target/blood-evidence/ and exits 1 if anything named is missing, failed or of another
// source. reference/blood-checks.tsv names the checks that replace each contract of
// .audit/blood-contracts.tsv. Only a full run without a problem proves the port.

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import {
  artifactNames,
  contractColumns,
  contractResults,
  executionOf,
  identityOf,
  linkOf,
  readTable,
  replacementColumns,
  reportProblems,
  rowProblems,
} from "./blood-checks.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const configurationFile = "reference/blood-evidence.json";
const replacementsFile = "reference/blood-checks.tsv";
const contractsFile = ".audit/blood-contracts.tsv";
const selectors = {
  executable: "MARA_BIN",
  addon: "MARA_NODE_ADDON",
  browser: "MARA_BROWSER_MODULE",
};
const hookName = /MARA_TEST_[A-Z_]*[A-Z]/g;

// Tests with host effects read the environment, so nothing else of the caller's reaches a run.
const inherited = [
  "PATH",
  "HOME",
  "USER",
  "TMPDIR",
  "XDG_CACHE_HOME",
  "XDG_CONFIG_HOME",
  "XDG_RUNTIME_DIR",
  "CARGO_HOME",
  "RUSTUP_HOME",
  "BLOOD_CC",
  "BLOOD_PKG_CACHE",
];
const environment = {
  ...Object.fromEntries(
    inherited.filter((name) => process.env[name]).map((name) => [name, process.env[name]]),
  ),
  LANG: "C.UTF-8",
};
const userCache = environment.XDG_CACHE_HOME ?? path.join(os.homedir(), ".cache");
const bloodEnvironment = { BLOOD_NO_RELR: "1" };

class Stop extends Error {}
const stop = (message) => {
  throw new Stop(message);
};
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const fileHash = (file) => sha256(fs.readFileSync(file));
const readJson = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
const writeJson = (file, value) => fs.writeFileSync(file, `${JSON.stringify(value, null, 1)}\n`);
const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);

/** Runs a command to its end. Its standard output is the result, and other output is shown. */
async function run(command, args, { cwd = root, env = {}, statuses = [0] } = {}) {
  const child = spawn(command, args, {
    cwd,
    env: { ...environment, ...env },
    stdio: ["ignore", "pipe", "inherit"],
  });
  const output = [];
  child.stdout.on("data", (chunk) => output.push(chunk));
  const { status, signal } = await new Promise((resolve, reject) => {
    child.on("error", (error) => reject(new Stop(`cannot run ${command}: ${error.message}`)));
    child.on("close", (status, signal) => resolve({ status, signal }));
  });
  const stdout = Buffer.concat(output).toString();
  if (statuses !== null && !statuses.includes(status)) {
    if (stdout !== "") process.stderr.write(stdout.slice(0, 4000));
    stop(`${path.basename(command)} ${args.join(" ")} ended with ${signal ?? status}`);
  }
  return { status, stdout };
}

const git = async (cwd, args, env = {}) => (await run("git", args, { cwd, env })).stdout;

/** The commit of a checkout and the tree of its files as they are now. */
async function sourceOf(checkout, scratch) {
  const index = { GIT_INDEX_FILE: path.join(scratch, "index") };
  await git(checkout, ["read-tree", "HEAD"], index);
  await git(checkout, ["add", "--all"], index);
  const tree = (await git(checkout, ["write-tree"], index)).trim();
  const [commit, committed] = (await git(checkout, ["rev-parse", "HEAD", "HEAD^{tree}"])).split(
    "\n",
  );
  return { commit, tree, clean: tree === committed };
}

/** A new copy of the source, which holds no ignored file and no output of an earlier run. */
async function copyOf(source, directory) {
  await git(root, ["clone", "--quiet", "--shared", "--no-checkout", root, directory]);
  await git(directory, ["update-ref", "--no-deref", "HEAD", source.commit]);
  await git(directory, ["read-tree", "-u", "--reset", source.tree]);
  return directory;
}

/** The part of a Blood workspace that a run needs to know. */
class Blood {
  constructor(checkout, scratch) {
    this.checkout = checkout;
    this.stores = path.join(scratch, "stores");
    this.environment = {
      ...bloodEnvironment,
      // `scripts/blood` keeps the store of each checkout in the user's cache.
      XDG_CACHE_HOME: this.stores,
      BLOOD_DB: path.join(this.stores, "db"),
      BLOOD_PKG_CACHE: environment.BLOOD_PKG_CACHE ?? path.join(userCache, "blood", "v1", "pkgs"),
    };
    this.directory = path.join(checkout, "blood");
    if (!fs.existsSync(path.join(this.directory, "workspace.blood"))) {
      stop("no evidence: this source has no blood/workspace.blood");
    }
    // The wrapper writes the generated sources. It is part of the source under test.
    const wrapper = path.join(checkout, "scripts", "blood");
    this.command = fs.existsSync(wrapper) ? [wrapper] : ["blood", "--frozen"];
  }

  async run(args, options = {}) {
    const [command, ...first] = this.command;
    return run(command, [...first, ...args], {
      cwd: this.directory,
      ...options,
      env: { ...this.environment, ...options.env },
    });
  }

  /** Whether this run made a store of its own. */
  hasStore() {
    return (
      fs.existsSync(this.stores) &&
      fs.readdirSync(this.stores, { recursive: true }).some((name) => path.basename(name) === "k2")
    );
  }

  async json(args, options) {
    const { stdout } = await this.run(["--json", ...args], options);
    try {
      return { text: stdout, value: JSON.parse(stdout) };
    } catch {
      return stop(`blood ${args.join(" ")} printed no JSON: ${stdout.slice(0, 200)}`);
    }
  }

  /** The pinned compiler, and what it reads as the source of the tests. */
  async identity() {
    const manifest = fs.readFileSync(path.join(this.directory, "workspace.blood"), "utf8");
    const pin = /^[^/\n]*\btoolchain:\s*"([^"]+)"/m.exec(manifest)?.[1];
    if (pin === undefined) stop("blood/workspace.blood pins no `toolchain`");
    const version = (await this.run(["--version"])).stdout.trim();
    if (version.split(" ")[1] !== pin) stop(`blood/ pins Blood ${pin}, and ${version} ran`);
    if (this.hasStore()) stop("Blood's store is not new");
    const { value } = await this.json(["test", "--list"], { statuses: null });
    // Another store could be that of another checkout.
    if (!this.hasStore()) stop("scripts/blood used the store of another run");
    let identity;
    try {
      identity = identityOf(value);
    } catch (error) {
      stop(error.message);
    }
    return { version, ...identity };
  }

  /** The ignored files that the build reads, such as those that the wrapper writes. */
  async generated() {
    const files = await git(this.checkout, [
      "ls-files",
      "-z",
      "--others",
      "--ignored",
      "--exclude-standard",
      "--",
      "blood",
    ]);
    const names = files.split("\0").filter(Boolean).sort();
    return Object.fromEntries(
      names.map((name) => [name, fileHash(path.join(this.checkout, name))]),
    );
  }

  /** Builds an artifact into `directory` and gives what it is. */
  async build(name, { build, file }, directory) {
    const output = path.join(directory, name, file);
    fs.mkdirSync(path.dirname(output), { recursive: true });
    const { value } = await this.json(["build", ...build, "-o", output], { statuses: null });
    if (value.ok !== true || !fs.existsSync(output)) {
      const why = value.message ?? value.error ?? JSON.stringify(value.diagnostics ?? value);
      stop(`cannot build the artifact ${name}: ${why}`);
    }
    return {
      file: path.join("artifacts", name, file),
      build,
      evaluated: value.evaluated,
      size: fs.statSync(output).size,
      sha256: fileHash(output),
    };
  }
}

/** The parts of a full proof. */
const partsOf = ({ suites }) => [
  "tests",
  ...artifactNames,
  ...Object.keys(suites).map((name) => `suite:${name}`),
];

/** The configuration of a source, checked, because a misread one would leave out a part. */
function configurationOf(checkout) {
  const file = path.join(checkout, configurationFile);
  if (!fs.existsSync(file)) stop(`no ${configurationFile}`);
  const configuration = readJson(file);
  const wrong = (why) => stop(`${configurationFile}: ${why}`);
  const strings = (value) =>
    Array.isArray(value) && value.every((entry) => typeof entry === "string");
  if (configuration.format_version !== 1) wrong("`format_version` is not 1");
  const { artifacts, suites } = configuration;
  if (!same(Object.keys(artifacts ?? {}).sort(), [...artifactNames].sort())) {
    wrong(`\`artifacts\` does not name exactly ${artifactNames.join(", ")}`);
  }
  for (const [name, artifact] of Object.entries(artifacts)) {
    if (artifact === null) continue;
    if (!strings(artifact.build) || typeof artifact.file !== "string") {
      wrong(`the artifact ${name} needs \`build\` and \`file\``);
    }
    if (path.basename(artifact.file) !== artifact.file) wrong(`the file of ${name} is a path`);
    // A build of the wrong profile would pass every check but those of speed and of hooks.
    const profile = name === "test" ? "--dev" : "--release";
    if (!artifact.build.includes(profile)) wrong(`the artifact ${name} is no ${profile} build`);
    if (name !== "test" && typeof artifact.packaged !== "string") {
      wrong(`the artifact ${name} needs \`packaged\``);
    }
  }
  for (const [name, suite] of Object.entries(suites ?? wrong("no `suites`"))) {
    const known = strings(suite.needs) && suite.needs.every((need) => artifactNames.includes(need));
    const executable = suite.needs?.[0];
    if (!known || (executable !== "test" && executable !== "release")) {
      wrong(`the suite ${name} needs \`needs\`, with the executable first`);
    }
    if (!strings(suite.args) || typeof suite.filter !== "string") {
      wrong(`the suite ${name} needs \`args\` and \`filter\``);
    }
  }
  return configuration;
}

/** Why the hooks of the tests are not in the test build alone (ADR-PORT-HOOKS). */
function hookProblems(checkout, artifacts, directory, complete) {
  const names = (file) => new Set(fs.readFileSync(file, "latin1").match(hookName) ?? []);
  const found = Object.fromEntries(
    Object.entries(artifacts).map(([name, { file }]) => [name, names(path.join(directory, file))]),
  );
  const problems = [];
  for (const [name, hooks] of Object.entries(found)) {
    if (name !== "test" && hooks.size > 0) {
      problems.push(`wrong profile: the artifact ${name} has the hooks ${[...hooks].join(", ")}`);
    }
  }
  if (found.test === undefined) return problems;
  if (found.test.size === 0) problems.push("wrong profile: the artifact test has no hook");
  const reference = path.join(checkout, "crates", "mara", "src", "hooks.rs");
  if (complete && fs.existsSync(reference)) {
    const absent = [...names(reference)].filter((name) => !found.test.has(name));
    if (absent.length > 0) problems.push(`the artifact test lacks the hooks ${absent.join(", ")}`);
  }
  return problems;
}

/** Why the files of `packages` are not the artifacts of this run. */
async function packageProblems(packages, artifacts, configuration, scratch, complete) {
  const problems = [];
  const found = new Set();
  for (const [index, tarball] of packages.entries()) {
    const directory = path.join(scratch, `package-${index}`);
    fs.mkdirSync(directory);
    await run("tar", ["-xzf", tarball, "-C", directory]);
    for (const name of artifactNames) {
      const packaged = configuration.artifacts[name]?.packaged;
      if (packaged === undefined) continue;
      const file = path.join(directory, "package", packaged);
      if (!fs.existsSync(file)) continue;
      found.add(name);
      if (artifacts[name] === undefined) {
        problems.push(`${path.basename(tarball)} holds ${packaged}, which this run did not build`);
      } else if (fileHash(file) !== artifacts[name].sha256) {
        problems.push(`${path.basename(tarball)} holds another ${packaged} than this run built`);
      }
    }
  }
  if (packages.length > 0 && found.size === 0) problems.push("the packages hold no artifact");
  if (complete) {
    for (const name of artifactNames.filter((name) => name !== "test" && !found.has(name))) {
      problems.push(`no package holds the artifact ${name}: name it with --package`);
    }
  }
  return problems;
}

/** Runs one nextest suite on the artifacts, and gives the path of its report. */
async function runSuite(checkout, suite, { files, filter, report }) {
  const junit = path.join(checkout, "target", "nextest", "default", "junit.xml");
  fs.rmSync(junit, { force: true });
  const expression = filter === undefined ? suite.filter : `(${suite.filter}) & (${filter})`;
  const args = ["nextest", "run", "--locked", "--no-fail-fast", ...suite.args, "-E", expression];
  const { status } = await run("cargo", args, { cwd: checkout, env: files, statuses: null });
  if (!fs.existsSync(junit)) stop(`no evidence: no report of cargo ${args.join(" ")}`);
  fs.copyFileSync(junit, report);
  return { command: ["cargo", ...args], passed: status === 0 };
}

/** What the suites need in a new copy: compiled dependencies, Soufflé and the Node packages. */
async function prepareSuites(checkout, artifacts, directory) {
  const builds = path.join(root, "target", "debug", "build");
  if (fs.existsSync(builds)) {
    const crates = new Set(fs.readdirSync(path.join(root, "crates")));
    const copy = path.join(checkout, "target", "debug", "build");
    fs.mkdirSync(copy, { recursive: true });
    for (const name of fs.readdirSync(builds).filter((name) => !crates.has(name))) {
      await run("cp", ["-a", "--reflink=auto", path.join(builds, name), copy]);
    }
  }
  await run(path.join(checkout, "souffle", "cached.sh"), ["native"], { cwd: checkout });
  for (const { file } of Object.values(artifacts)) {
    fs.copyFileSync(
      path.join(checkout, "target", "souffle-2.5", "souffle"),
      path.join(directory, path.dirname(file), "souffle"),
    );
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

/** Has Mara match the reports of `evidence` with the tests of `source`, and judges the result. */
async function judge(evidence, directory, source, scratch, mara) {
  const { complete, label } = evidence;
  const project = await copyOf(source, path.join(scratch, "project"));
  const rows = path.join(scratch, "rows");
  fs.mkdirSync(rows);
  const maraRun = (args) => run(mara, ["--no-daemon", ...args], { cwd: project });
  const read = async (name, args) => {
    const output = path.join(rows, `${name}.json`);
    await maraRun([...args, "--output", output]);
    return readJson(output);
  };

  const sources = (await git(project, ["ls-files", "-z", "--", "blood"]))
    .split("\0")
    .filter((file) => file.endsWith(".blood") && path.basename(file) !== "package.blood")
    .filter((file) => path.basename(file) !== "workspace.blood");
  // The port's own configuration decides, once it indexes Blood.
  const configuration = path.join(project, ".mara", "config.toml");
  if (
    sources.length > 0 &&
    !/^\[code\.languages\.blood\]/m.test(fs.readFileSync(configuration, "utf8"))
  ) {
    await maraRun(["code", "add", "blood"]);
    const added = fs.readFileSync(configuration, "utf8");
    // The fixtures of Mara's own tests hold Blood files whose markers name no item.
    const narrowed = added.replace('include = ["**/*.blood"]', 'include = ["blood/**/*.blood"]');
    if (narrowed === added) stop("`mara code add blood` indexes other files than **/*.blood");
    fs.writeFileSync(configuration, narrowed);
  }

  const cases = [];
  const readReport = async (name, args) =>
    cases.push(
      ...(await read(`cases-${name}`, ["results", "read", ...args, "--candidate", label])),
    );
  if (evidence.tests !== undefined) {
    const report = path.join(directory, evidence.tests.report);
    const named = sources.flatMap((file) => ["--source", file]);
    await readReport("blood", [report, "--reporter", "blood", ...named]);
  }
  const unreached = new Set();
  if (Object.keys(evidence.suites).length > 0) {
    const metadata = path.join(scratch, "metadata.json");
    const args = ["metadata", "--format-version", "1", "--no-deps"];
    fs.writeFileSync(metadata, (await run("cargo", args, { cwd: project })).stdout);
    const nextest = ["--reporter", "nextest", "--cargo-metadata", metadata];
    for (const [name, { report, control }] of Object.entries(evidence.suites)) {
      await readReport(name, [path.join(directory, report), ...nextest]);
      if (control === undefined) continue;
      const args = [path.join(directory, control), ...nextest, "--candidate", label];
      const without = await read(`control-${name}`, ["results", "read", ...args]);
      for (const [, , name, , result] of without) if (result === "pass") unreached.add(name);
    }
  }
  const all = path.join(rows, "cases.json");
  writeJson(all, cases);

  const inputs = ["--input", `candidate=${label}`, "--input", `test_case=@${all}`];
  if (complete) inputs.push("--complete", "test_case");
  const query = (kind, name) => read(name, ["query", kind, name, ...inputs]);
  const [execution, links, unmatched] = await Promise.all([
    query("view", "test-execution").then((all) => all.map(executionOf)),
    query("view", "test-results").then((all) => all.map(linkOf)),
    query("execute", "unmatched-cases"),
  ]);
  const problems = rowProblems({
    execution,
    unmatched,
    ranBloodTests: evidence.tests !== undefined,
    complete,
  });

  let contracts;
  if (fs.existsSync(path.join(project, contractsFile))) {
    const table = (file, columns) =>
      readTable(fs.readFileSync(path.join(project, file), "utf8"), file, columns);
    contracts = contractResults({
      contracts: table(contractsFile, contractColumns),
      replacements: table(replacementsFile, replacementColumns),
      execution,
      links,
      unreached,
    });
    problems.push(...contracts.problems);
    writeJson(path.join(rows, "contracts.json"), contracts.results);
    const unproven = contracts.results.filter(({ proven }) => !proven);
    if (complete) {
      problems.push(...unproven.map(({ contract, why }) => `unproven: ${contract}: ${why}`));
    }
  } else if (complete) {
    problems.push(`no contract list: ${contractsFile} is missing`);
  }
  return { rows, problems, execution, contracts: contracts?.results };
}

/** The identity of evidence: its commit, and a hash of all it says about what ran and came out. */
function labelOf({ source, ...rest }) {
  const name = source.clean ? source.commit : `${source.commit}+tree.${source.tree}`;
  return `${name}+blood.${sha256(JSON.stringify({ source, ...rest })).slice(0, 24)}`;
}

function report(evidence, { problems, execution, contracts }, directory) {
  const ran = execution.filter(({ name }) => name !== "");
  const passed = ran.filter(({ state }) => state === "pass").length;
  const { tests } = evidence;
  console.log(`\nBlood evidence of ${evidence.label}`);
  console.log(
    evidence.complete
      ? "Parts: all of the full proof"
      : `PARTIAL evidence, only of ${evidence.parts.join(", ")}. It does not prove the port.`,
  );
  console.log(`Compiler: ${evidence.blood.version}, ${evidence.blood.compiler_hash}`);
  console.log(
    `Cases: ${passed} of ${ran.length} passed` +
      (tests === undefined ? "" : `, ${tests.cached} from Blood's cache`),
  );
  for (const [name, { sha256: hash, size }] of Object.entries(evidence.artifacts)) {
    console.log(`Artifact ${name}: ${hash}, ${size} bytes`);
  }
  if (contracts === undefined) console.log(`Contracts: no ${contractsFile} in this source`);
  else {
    const proven = contracts.filter((contract) => contract.proven).length;
    console.log(`Contracts of Rust alone: ${proven} proven, ${contracts.length - proven} not`);
  }
  console.log(`Saved: ${path.relative(root, directory)}/`);
  for (const problem of problems) console.error(`blood-evidence: ${problem}`);
  if (problems.length > 0) process.exitCode = 1;
}

async function record(options, named, scratch) {
  const source = await sourceOf(root, scratch);
  const complete = named.length === 0;
  if (complete && !source.clean)
    stop("the full proof needs a clean Git tree: commit or name parts");
  if (complete && options.filter !== undefined) {
    stop("--filter gives only partial evidence: name parts");
  }
  // Evidence of an earlier run may not stand for this one.
  const saved = path.join(root, "target", "blood-evidence");
  fs.rmSync(saved, { recursive: true, force: true });
  fs.mkdirSync(path.dirname(saved), { recursive: true });

  const checkout = await copyOf(source, path.join(scratch, "source"));
  const configuration = configurationOf(checkout);
  const suiteNames = Object.keys(configuration.suites);
  const every = partsOf(configuration);
  const unknown = named.filter((part) => !every.includes(part));
  if (unknown.length > 0) stop(`no part ${unknown.join(", ")}: name some of ${every.join(", ")}`);
  const suites = suiteNames.filter((name) => complete || named.includes(`suite:${name}`));
  const parts = complete ? every : every.filter((part) => named.includes(part));
  const wanted = artifactNames.filter(
    (name) =>
      parts.includes(name) ||
      suites.some((suite) => configuration.suites[suite].needs.includes(name)),
  );
  const undefinedArtifacts = wanted.filter((name) => configuration.artifacts[name] === null);
  if (undefinedArtifacts.length > 0) {
    stop(`no evidence: ${configurationFile} has no build of ${undefinedArtifacts.join(", ")}`);
  }

  const directory = path.join(scratch, "evidence");
  fs.mkdirSync(directory);
  const blood = new Blood(checkout, scratch);
  const identity = await blood.identity();
  const problems = [];

  const evidence = {
    format_version: 1,
    source,
    complete,
    parts,
    filter: options.filter ?? null,
    environment: bloodEnvironment,
    blood: identity,
    generated: await blood.generated(),
    artifacts: {},
    packages: {},
    suites: {},
  };
  if (parts.includes("tests")) {
    // A verdict from the cache is of an earlier run, whatever it reached.
    const env = { BLOOD_NO_VERDICT_CACHE: "1" };
    const { text, value } = await blood.json(["test"], { env, statuses: null });
    fs.writeFileSync(path.join(directory, "blood.json"), text);
    evidence.tests = {
      report: "blood.json",
      sha256: sha256(text),
      cached: value.cached,
      executed: value.executed,
    };
    problems.push(...reportProblems(value, identity));
  }
  for (const name of wanted) {
    evidence.artifacts[name] = await blood.build(
      name,
      configuration.artifacts[name],
      path.join(directory, "artifacts"),
    );
  }
  const { artifacts } = evidence;
  if (
    artifacts.test &&
    artifacts.release &&
    artifacts.test.evaluated !== artifacts.release.evaluated
  ) {
    problems.push("the test and release executables are of different source");
  }
  problems.push(...hookProblems(checkout, artifacts, directory, complete));
  for (const given of options.artifact ?? []) {
    const [, name, file] =
      /^([^=]+)=(.+)$/.exec(given) ?? stop(`--artifact ${given}: <name>=<file>`);
    if (artifacts[name] === undefined) stop(`--artifact ${name}: this run builds no such artifact`);
    if (fileHash(path.resolve(file)) !== artifacts[name].sha256) {
      problems.push(`${file} is not the artifact ${name} that this source builds`);
    }
  }
  const packages = (options.package ?? []).map((file) => path.resolve(file));
  for (const file of packages) evidence.packages[path.basename(file)] = fileHash(file);
  problems.push(...(await packageProblems(packages, artifacts, configuration, scratch, complete)));

  if (suites.length > 0) await prepareSuites(checkout, artifacts, directory);
  const replacements = readTable(
    fs.readFileSync(path.join(checkout, replacementsFile), "utf8"),
    replacementsFile,
    replacementColumns,
  );
  for (const name of suites) {
    const suite = configuration.suites[name];
    const file = `${name}.xml`;
    const files = selected(suite.needs, artifacts, directory);
    const { command, passed } = await runSuite(checkout, suite, {
      files,
      filter: options.filter,
      report: path.join(directory, file),
    });
    if (!passed) problems.push(`the suite ${name} failed`);
    evidence.suites[name] = { report: file, command };
    if (replacements.some(({ runner }) => runner === "nextest")) {
      // A test that passes without the artifact says nothing about it.
      const control = `${name}-control.xml`;
      await runSuite(checkout, suite, {
        files: selected(suite.needs, artifacts, directory, true),
        filter: options.filter,
        report: path.join(directory, control),
      });
      evidence.suites[name].control = control;
    }
    for (const kind of ["report", "control"]) {
      const saved = evidence.suites[name][kind];
      if (saved) evidence.suites[name][`${kind}_sha256`] = fileHash(path.join(directory, saved));
    }
  }

  // Nothing that the reports are of may have changed while they were made.
  for (const [name, { file, sha256: hash }] of Object.entries(artifacts)) {
    if (fileHash(path.join(directory, file)) !== hash) stop(`the artifact ${name} changed`);
  }
  if ((await sourceOf(checkout, scratch)).tree !== source.tree) {
    stop("no evidence: the run changed its own source");
  }
  evidence.label = labelOf(evidence);
  const version = (await run(options.mara, ["--version"])).stdout.trim();
  const judged = await judge(evidence, directory, source, scratch, options.mara);
  if (!same(await sourceOf(root, scratch), source)) {
    stop("no evidence: the source changed during the run");
  }
  judged.problems.unshift(...problems);
  writeJson(path.join(directory, "run.json"), evidence);
  writeJson(path.join(directory, "result.json"), { mara: version, problems: judged.problems });
  fs.cpSync(judged.rows, directory, { recursive: true });
  // The cache can be on another file system, so an interrupted copy must not look complete.
  const partial = `${saved}.${path.basename(scratch)}`;
  await run("cp", ["-a", "--reflink=auto", directory, partial]);
  fs.renameSync(partial, saved);
  report(evidence, judged, saved);
}

/** Whether saved evidence is of the source that is here now, by reading and building it again. */
async function recheck(options, directory, scratch) {
  const evidence = readJson(path.join(directory, "run.json"));
  if (evidence.format_version !== 1) stop("run.json has another `format_version`");
  const { label, ...rest } = evidence;
  const problems = [];
  if (labelOf(rest) !== label) problems.push("relabeled: the label is not that of run.json");
  const saved = [
    ...(evidence.tests ? [[evidence.tests.report, evidence.tests.sha256]] : []),
    ...Object.values(evidence.artifacts).map(({ file, sha256: hash }) => [file, hash]),
    ...Object.values(evidence.suites).flatMap((suite) => [
      [suite.report, suite.report_sha256],
      ...(suite.control ? [[suite.control, suite.control_sha256]] : []),
    ]),
  ];
  for (const [file, hash] of saved) {
    const full = path.join(directory, file);
    if (!fs.existsSync(full)) stop(`no evidence: ${file} is missing`);
    if (fileHash(full) !== hash) problems.push(`${file} is not the file of the run`);
  }

  const source = await sourceOf(root, scratch);
  if (!same(source, evidence.source)) {
    problems.push(
      `stale evidence: it is of ${evidence.source.commit} with the tree ${evidence.source.tree}, ` +
        `and this is ${source.commit} with ${source.tree}`,
    );
  }
  const checkout = await copyOf(source, path.join(scratch, "source"));
  const configuration = configurationOf(checkout);
  if (evidence.complete) {
    const present = [
      ...(evidence.tests ? ["tests"] : []),
      ...artifactNames.filter((name) => evidence.artifacts[name]),
      ...Object.keys(evidence.suites).map((name) => `suite:${name}`),
    ];
    if (!same(present, partsOf(configuration)) || Object.keys(evidence.packages).length === 0) {
      problems.push("partial evidence is marked as the full proof");
    }
    if (!source.clean) problems.push("the full proof needs a clean Git tree");
  }
  const blood = new Blood(checkout, scratch);
  const identity = await blood.identity();
  if (identity.version !== evidence.blood.version) problems.push("another version of Blood");
  if (evidence.tests !== undefined) {
    const report = readJson(path.join(directory, evidence.tests.report));
    problems.push(...reportProblems(report, identity));
  }
  if (!same(await blood.generated(), evidence.generated)) {
    problems.push("stale evidence: the generated sources differ");
  }
  for (const [name, { sha256: hash }] of Object.entries(evidence.artifacts)) {
    const definition = configuration.artifacts[name];
    if (definition === null) {
      problems.push(`${configurationFile} has no build of ${name}`);
      continue;
    }
    const again = await blood.build(name, definition, path.join(scratch, "again"));
    if (again.sha256 !== hash) problems.push(`stale artifact: this source builds another ${name}`);
  }
  problems.push(...hookProblems(checkout, evidence.artifacts, directory, evidence.complete));
  const judged = await judge(evidence, directory, source, scratch, options.mara);
  problems.push(...readJson(path.join(directory, "result.json")).problems);
  judged.problems = [...new Set([...problems, ...judged.problems])];
  report(evidence, judged, directory);
}

const { values, positionals } = (() => {
  try {
    return parseArgs({
      allowPositionals: true,
      options: {
        mara: { type: "string", default: "mara" },
        artifact: { type: "string", multiple: true },
        package: { type: "string", multiple: true },
        filter: { type: "string" },
      },
    });
  } catch (error) {
    console.error(`blood-evidence: ${error.message}`);
    process.exit(2);
  }
})();
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => process.exit(1));
// On disk and outside every checkout, as the store of a copy has to be.
const work = path.join(userCache, "mara-build", "blood-evidence");
fs.mkdirSync(work, { recursive: true });
const scratch = fs.mkdtempSync(path.join(work, "run-"));
process.on("exit", () => fs.rmSync(scratch, { recursive: true, force: true }));
try {
  if (positionals[0] === "check") {
    const directory = path.resolve(positionals[1] ?? path.join(root, "target", "blood-evidence"));
    if (positionals.length > 2 || !fs.existsSync(path.join(directory, "run.json"))) {
      stop(`no evidence in ${directory}`);
    }
    await recheck(values, directory, scratch);
  } else await record(values, positionals, scratch);
} catch (error) {
  if (!(error instanceof Stop)) throw error;
  console.error(`blood-evidence: ${error.message}`);
  process.exitCode = 1;
}
