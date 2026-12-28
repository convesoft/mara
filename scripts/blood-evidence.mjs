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
// A relative file is one of the caller's directory. A new run ends the evidence of the last one before
// it checks its options, by its marker in target/blood-evidence.runs/. Only the run that started last
// saves its evidence. It refuses a file that needs target/blood-evidence/, which it replaces, and then
// leaves that in place.
//
// `check` takes all but --filter, and compares the given files with what this source builds now. A
// report of nextest does not say which source it tested, so `check` runs the suites again.
//
// Each run has a new Blood store for its new copy. A store belongs to the checkout that made it: used
// from another one, Blood reads the source of the first, and only a warning tells.
//
// It writes target/blood-evidence/ and exits 1 if anything named is missing, failed or of another
// source. reference/blood-checks.tsv and the tables of reference/blood-checks/ name the checks that
// replace each contract of .audit/blood-contracts.tsv. Only a full run without a problem proves the
// port, and only its result.json is `complete`.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import {
  artifactNames,
  changedCases,
  contractColumns,
  contractResults,
  coverageProblems,
  executionOf,
  identityOf,
  linkOf,
  readTable,
  replacementColumns,
  reportFaults,
  reportProblems,
  rowProblems,
  suiteProblems,
} from "./blood-checks.mjs";
import {
  Stop,
  copyOf,
  environment,
  fileHash,
  git,
  readJson,
  root,
  run,
  sha256,
  sourceOf,
  stop,
} from "./blood-process.mjs";
import {
  discardSaved,
  requireValid,
  savedDirectory,
  saveEvidence,
  startAttempt,
} from "./blood-saved.mjs";
import { runSuites } from "./blood-suites.mjs";

const configurationFile = "reference/blood-evidence.json";
const replacementsFile = "reference/blood-checks.tsv";
const replacementsDirectory = "reference/blood-checks";
const contractsFile = ".audit/blood-contracts.tsv";
const hookName = /MARA_TEST_[A-Z_]*[A-Z]/g;

const userCache = environment.XDG_CACHE_HOME ?? path.join(os.homedir(), ".cache");
const bloodEnvironment = { BLOOD_NO_RELR: "1" };

const writeJson = (file, value) => fs.writeFileSync(file, `${JSON.stringify(value, null, 1)}\n`);
const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);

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
    const [executable, ...modules] = strings(suite.needs) ? suite.needs : [];
    // MARA_BIN selects one executable, so a second one would replace the first.
    if (
      !["test", "release"].includes(executable) ||
      !modules.every((need) => ["addon", "browser"].includes(need)) ||
      new Set(modules).size !== modules.length
    ) {
      wrong(`\`needs\` of the suite ${name} is not one executable, then addon or browser`);
    }
    if (!strings(suite.args) || typeof suite.filter !== "string") {
      wrong(`the suite ${name} needs \`args\` and \`filter\``);
    }
    // The tests ask their own build whether the executable has hooks.
    const profiles = suite.args.filter((arg) => /^(-r|--release|--cargo-profile.*)$/.test(arg));
    if (!same(profiles, executable === "release" ? ["--release"] : [])) {
      wrong(`the suite ${name} tests the ${executable} executable in another profile`);
    }
  }
  return configuration;
}

/** The checks that replace contracts: those of the root table, then of each table by its name. */
function replacementsOf(checkout) {
  const directory = path.join(checkout, replacementsDirectory);
  const names = fs.existsSync(directory) ? fs.readdirSync(directory).sort() : [];
  const files = [replacementsFile, ...names.map((name) => `${replacementsDirectory}/${name}`)];
  return files.flatMap((file) => {
    const full = path.join(checkout, file);
    if (!file.endsWith(".tsv") || !fs.existsSync(full) || !fs.statSync(full).isFile()) {
      stop(`${file} is no table of checks`);
    }
    try {
      return readTable(fs.readFileSync(full, "utf8"), file, replacementColumns);
    } catch (error) {
      return stop(error.message);
    }
  });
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

/** The file of the command `name`, which is a path if it has a separator, and else one of PATH. */
function commandFile(name) {
  const isCommand = (file) => {
    try {
      fs.accessSync(file, fs.constants.X_OK);
      return fs.statSync(file).isFile();
    } catch {
      return false;
    }
  };
  const isPath = name.includes(path.sep);
  const directories = isPath ? [""] : (environment.PATH ?? "").split(path.delimiter);
  // Commands run in a copy of the source, so a path relative to the caller's directory ends here.
  const file = directories.map((directory) => path.resolve(directory, name)).find(isCommand);
  return file ?? stop(isPath ? `no executable file ${name}` : `no command ${name} on PATH`);
}

/** The files that the options name, which must exist before a long run starts. */
function givenFiles(options) {
  const existing = (file) => {
    const full = path.resolve(file);
    if (!fs.existsSync(full) || !fs.statSync(full).isFile()) stop(`no file ${file}`);
    return full;
  };
  const executables = (options.artifact ?? []).map((given) => {
    const [, name, file] =
      /^([^=]+)=(.+)$/.exec(given) ?? stop(`--artifact ${given}: <name>=<file>`);
    return { name, file: existing(file) };
  });
  const packages = (options.package ?? []).map(existing);
  return { executables, packages, mara: commandFile(options.mara) };
}

/** Every file that the options name, which a run may not remove. */
const filesOf = ({ executables, packages, mara }) => [
  ...executables.map(({ file }) => file),
  ...packages,
  mara,
];

/** Stops if `executables` name an artifact that is not among the `built`. */
function requireBuilt(executables, built) {
  for (const { name } of executables) {
    if (!built.includes(name)) stop(`--artifact ${name}: this run builds no such artifact`);
  }
}

/** Why `executables` are not the artifacts that this source builds. */
function executableProblems(executables, artifacts) {
  requireBuilt(executables, Object.keys(artifacts));
  return executables.flatMap(({ name, file }) => {
    return fileHash(file) === artifacts[name].sha256
      ? []
      : [`${file} is not the artifact ${name} that this source builds`];
  });
}

/** Why the files of `packages` are not the artifacts of this run. */
async function packageProblems(packages, artifacts, configuration, scratch, complete) {
  const problems = [];
  const found = new Set();
  for (const tarball of packages) {
    const directory = fs.mkdtempSync(path.join(scratch, "package-"));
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

/** A copy of `source` that Mara reads: with the Blood sources indexed, and what Cargo says of it. */
async function projectOf(source, scratch, mara, hasSuites) {
  const directory = await copyOf(source, path.join(scratch, "project"));
  const sources = (await git(directory, ["ls-files", "-z", "--", "blood"]))
    .split("\0")
    .filter((file) => file.endsWith(".blood") && path.basename(file) !== "package.blood")
    .filter((file) => path.basename(file) !== "workspace.blood");
  // The port's own configuration decides, once it indexes Blood.
  const configuration = path.join(directory, ".mara", "config.toml");
  if (
    sources.length > 0 &&
    !/^\[code\.languages\.blood\]/m.test(fs.readFileSync(configuration, "utf8"))
  ) {
    await run(mara, ["--no-daemon", "code", "add", "blood"], { cwd: directory });
    const added = fs.readFileSync(configuration, "utf8");
    // The fixtures of Mara's own tests hold Blood files whose markers name no item.
    const narrowed = added.replace('include = ["**/*.blood"]', 'include = ["blood/**/*.blood"]');
    if (narrowed === added) stop("`mara code add blood` indexes other files than **/*.blood");
    fs.writeFileSync(configuration, narrowed);
  }

  const metadata = path.join(scratch, "metadata.json");
  if (hasSuites) {
    const args = ["metadata", "--format-version", "1", "--no-deps"];
    fs.writeFileSync(metadata, (await run("cargo", args, { cwd: directory })).stdout);
  }
  return { directory, sources, metadata, mara };
}

/**
 * Has Mara match the reports of `ran` with the tests of `project`, and judges the result. The rows
 * go to the new directory `rows`. `ran` has the paths of the reports: `tests` of Blood, and those of
 * the suites in `results`, below `reports`. Its `problems` say why these are not of a run that
 * passed. Without `isValid`, Blood's report is not of this source, and none of its cases counts.
 */
async function judge(project, evidence, ran, rows) {
  const { label } = evidence;
  const full = evidence.requested === "full";
  fs.mkdirSync(rows);
  const read = async (name, args) => {
    const output = path.join(rows, `${name}.json`);
    const command = ["--no-daemon", ...args, "--output", output];
    await run(project.mara, command, { cwd: project.directory });
    return readJson(output);
  };

  const cases = [];
  const problems = [...ran.problems];
  const hasTests = ran.tests !== undefined && ran.isValid;
  if (hasTests) {
    const named = project.sources.flatMap((file) => ["--source", file]);
    const args = [ran.tests, "--reporter", "blood", ...named, "--candidate", label];
    cases.push(...(await read("cases-blood", ["results", "read", ...args])));
  }
  const unreached = new Set();
  const suites = {};
  const nextest = ["--reporter", "nextest", "--cargo-metadata", project.metadata];
  const readSuite = (name, file) =>
    read(name, ["results", "read", path.join(ran.reports, file), ...nextest, "--candidate", label]);
  for (const [name, { report, control, enabled }] of Object.entries(ran.results)) {
    suites[name] = await readSuite(`cases-${name}`, report);
    cases.push(...suites[name]);
    problems.push(...suiteProblems(name, enabled, suites[name]));
    if (control === undefined) continue;
    const without = await readSuite(`control-${name}`, control);
    problems.push(...suiteProblems(`${name} without artifacts`, enabled, without));
    for (const [, , name, , result] of without) if (result === "pass") unreached.add(name);
  }
  if (ran.everyTest !== undefined) problems.push(...coverageProblems(ran.everyTest, ran.results));
  const all = path.join(rows, "cases.json");
  writeJson(all, cases);

  const inputs = ["--input", `candidate=${label}`, "--input", `test_case=@${all}`];
  // A failed run was to have every case, but its reports can lack some (ADR-TEST-EVIDENCE).
  if (full && problems.length === 0) inputs.push("--complete", "test_case");
  const query = (kind, name) => read(name, ["query", kind, name, ...inputs]);
  const [execution, links, unmatched] = await Promise.all([
    query("view", "test-execution").then((all) => all.map(executionOf)),
    query("view", "test-results").then((all) => all.map(linkOf)),
    query("execute", "unmatched-cases"),
  ]);
  problems.push(
    ...rowProblems({
      execution,
      unmatched,
      ranBloodTests: hasTests,
      complete: full,
      built: ran.everyTest,
    }),
  );

  let contracts;
  if (fs.existsSync(path.join(project.directory, contractsFile))) {
    const files = await git(project.directory, ["ls-files", "-z", "--", "crates"]);
    const text = fs.readFileSync(path.join(project.directory, contractsFile), "utf8");
    contracts = contractResults({
      contracts: readTable(text, contractsFile, contractColumns),
      replacements: ran.replacements,
      execution,
      links,
      unreached,
      files: new Set(files.split("\0")),
    });
    problems.push(...contracts.problems);
    writeJson(path.join(rows, "contracts.json"), contracts.results);
    const unproven = contracts.results.filter(({ proven }) => !proven);
    if (full) {
      problems.push(...unproven.map(({ contract, why }) => `unproven: ${contract}: ${why}`));
    }
  } else if (full) {
    problems.push(`no contract list: ${contractsFile} is missing`);
  }
  return { rows, problems, execution, suites, contracts: contracts?.results };
}

/** The identity of evidence: its commit, and a hash of all it says about what ran and came out. */
function labelOf({ source, ...rest }) {
  const name = source.clean ? source.commit : `${source.commit}+tree.${source.tree}`;
  return `${name}+blood.${sha256(JSON.stringify({ source, ...rest })).slice(0, 24)}`;
}

function report(evidence, { problems, execution, contracts, isStale }, directory) {
  const ran = execution.filter(({ name }) => name !== "");
  const passed = ran.filter(({ state }) => state === "pass").length;
  const { tests } = evidence;
  console.log(`\nBlood evidence of ${evidence.label}`);
  if (isStale) {
    console.log("INVALID evidence: the run is not one of this source. It proves nothing.");
  } else if (evidence.requested !== "full") {
    console.log(
      `PARTIAL evidence, only of ${evidence.parts.join(", ")}. It does not prove the port.`,
    );
  } else if (problems.length > 0) {
    console.log("FAILED full proof: every part was requested. It does not prove the port.");
  } else console.log("Parts: all of the full proof");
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

/** Stops unless the files of this checkout are still those of `source`. */
async function requireUnchanged(source, scratch) {
  if (!same(await sourceOf(root, scratch), source)) {
    stop("no evidence: the source changed during the run");
  }
}

async function record(options, given, named, scratch) {
  const source = await sourceOf(root, scratch);
  const complete = named.length === 0;
  if (complete && !source.clean)
    stop("the full proof needs a clean Git tree: commit or name parts");
  if (complete && options.filter !== undefined) {
    stop("--filter gives only partial evidence: name parts");
  }
  const packageNames = given.packages.map((file) => path.basename(file));
  if (new Set(packageNames).size !== packageNames.length) stop("two packages have the same name");
  const version = (await run(given.mara, ["--version"])).stdout.trim();

  const checkout = await copyOf(source, path.join(scratch, "source"));
  const configuration = configurationOf(checkout);
  const replacements = replacementsOf(checkout);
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
  requireBuilt(given.executables, wanted);
  await discardSaved(filesOf(given));
  const undefinedArtifacts = wanted.filter((name) => configuration.artifacts[name] === null);
  if (undefinedArtifacts.length > 0) {
    stop(`no evidence: ${configurationFile} has no build of ${undefinedArtifacts.join(", ")}`);
  }

  const directory = path.join(scratch, "evidence");
  fs.mkdirSync(directory);
  const blood = new Blood(checkout, scratch);
  const identity = await blood.identity();
  const problems = [];
  const ofReports = [];
  let isValid = true;

  const evidence = {
    format_version: 1,
    source,
    requested: complete ? "full" : "partial",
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
    ofReports.push(...reportProblems(value, identity));
    isValid = reportFaults(value, identity).length === 0;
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
  problems.push(...executableProblems(given.executables, artifacts));
  const { packages } = given;
  fs.mkdirSync(path.join(directory, "packages"));
  for (const file of packages) {
    const name = path.basename(file);
    fs.copyFileSync(file, path.join(directory, "packages", name));
    evidence.packages[name] = fileHash(file);
  }
  problems.push(...(await packageProblems(packages, artifacts, configuration, scratch, complete)));

  const ran = await runSuites(
    checkout,
    Object.fromEntries(suites.map((name) => [name, configuration.suites[name]])),
    {
      artifacts,
      directory,
      reports: directory,
      filter: options.filter,
      withControls: replacements.some(({ runner }) => runner === "nextest"),
      full: complete,
    },
  );
  for (const [name, { command, report, control, passed }] of Object.entries(ran.results)) {
    if (!passed) ofReports.push(`the suite ${name} failed`);
    const hashOf = (file) => fileHash(path.join(directory, file));
    evidence.suites[name] = { report, command, passed, report_sha256: hashOf(report) };
    if (control) Object.assign(evidence.suites[name], { control, control_sha256: hashOf(control) });
  }

  // Nothing that the reports are of may have changed while they were made.
  for (const [name, { file, sha256: hash }] of Object.entries(artifacts)) {
    if (fileHash(path.join(directory, file)) !== hash) stop(`the artifact ${name} changed`);
  }
  if ((await sourceOf(checkout, scratch)).tree !== source.tree) {
    stop("no evidence: the run changed its own source");
  }
  evidence.label = labelOf(evidence);
  const project = await projectOf(source, scratch, given.mara, suites.length > 0);
  const judged = await judge(
    project,
    evidence,
    {
      ...ran,
      ...(evidence.tests && { tests: path.join(directory, evidence.tests.report) }),
      reports: directory,
      replacements,
      isValid,
      problems: ofReports,
    },
    path.join(scratch, "rows"),
  );
  await requireUnchanged(source, scratch);
  judged.problems.unshift(...problems);
  writeJson(path.join(directory, "run.json"), evidence);
  writeJson(path.join(directory, "result.json"), {
    mara: version,
    complete: complete && judged.problems.length === 0,
    problems: judged.problems,
  });
  fs.cpSync(judged.rows, directory, { recursive: true });
  await saveEvidence(directory, filesOf(given));
  report(evidence, judged, savedDirectory);
}

/** The hash of each file below `directory`, by its path. */
const hashesOf = (directory) =>
  Object.fromEntries(
    fs
      .readdirSync(directory, { recursive: true })
      .sort()
      .filter((name) => fs.statSync(path.join(directory, name)).isFile())
      .map((name) => [name, fileHash(path.join(directory, name))]),
  );

/** Whether saved evidence is of the source that is here now, by reading and building it again. */
async function recheck(options, given, original, scratch) {
  if (options.filter !== undefined) stop("check runs all that the evidence has: omit --filter");
  // Every step reads one copy, which has to be the evidence still at the end.
  const directory = path.join(scratch, "saved");
  await run("cp", ["-a", "--reflink=auto", `${original}/.`, directory]);
  const evidence = readJson(path.join(directory, "run.json"));
  if (evidence.format_version !== 1) stop("run.json has another `format_version`");
  const { label, ...rest } = evidence;
  // `problems` say that the evidence is not of this source, which takes all its credit, and `others`
  // what is wrong with a run of it.
  const problems = [];
  const others = [];
  if (labelOf(rest) !== label) problems.push("relabeled: the label is not that of run.json");
  const saved = [
    ...(evidence.tests ? [[evidence.tests.report, evidence.tests.sha256]] : []),
    ...Object.values(evidence.artifacts).map(({ file, sha256: hash }) => [file, hash]),
    ...Object.values(evidence.suites).flatMap((suite) => [
      [suite.report, suite.report_sha256],
      ...(suite.control ? [[suite.control, suite.control_sha256]] : []),
    ]),
    ...Object.entries(evidence.packages).map(([name, hash]) => [`packages/${name}`, hash]),
  ];
  for (const [file, hash] of saved) {
    const full = path.join(directory, file);
    if (!fs.existsSync(full)) stop(`no evidence: ${file} is missing`);
    if (fileHash(full) !== hash) problems.push(`${file} is not the file of the run`);
  }
  const full = evidence.requested === "full";
  const resultFile = path.join(directory, "result.json");
  if (!fs.existsSync(resultFile)) stop("no evidence: result.json is missing");
  const result = readJson(resultFile);
  if (result.complete !== (full && result.problems.length === 0)) {
    problems.push("result.json contradicts its problems or run.json");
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
  const replacements = replacementsOf(checkout);
  const present = [
    ...(evidence.tests ? ["tests"] : []),
    ...artifactNames.filter((name) => evidence.artifacts[name]),
    ...Object.keys(evidence.suites).map((name) => `suite:${name}`),
  ];
  for (const part of evidence.parts.filter((part) => !present.includes(part))) {
    problems.push(`no evidence: run.json has no result of ${part}`);
  }
  if (full || result.complete) {
    if (!full || evidence.filter !== null || !same(present, partsOf(configuration))) {
      problems.push("partial evidence is marked as the full proof");
    }
    if (!source.clean) problems.push("the full proof needs a clean Git tree");
  }
  const blood = new Blood(checkout, scratch);
  const identity = await blood.identity();
  for (const key of Object.keys(identity)) {
    if (!same(evidence.blood[key], identity[key])) {
      problems.push(`stale evidence: Blood gives another \`${key}\` for this source`);
    }
  }
  const tests = evidence.tests && path.join(directory, evidence.tests.report);
  const ofTests = tests ? reportProblems(readJson(tests), identity) : [];
  const isValid = !tests || reportFaults(readJson(tests), identity).length === 0;
  if (!same(await blood.generated(), evidence.generated)) {
    problems.push("stale evidence: the generated sources differ");
  }
  const again = path.join(scratch, "again");
  const artifacts = {};
  for (const [name, artifact] of Object.entries(evidence.artifacts)) {
    const definition = configuration.artifacts[name];
    if (!definition) {
      problems.push(`${configurationFile} has no build of ${name}`);
      continue;
    }
    artifacts[name] = await blood.build(name, definition, path.join(again, "artifacts"));
    if (!same(artifacts[name], artifact)) {
      problems.push(`stale artifact: this source builds another ${name}`);
    }
  }
  others.push(...hookProblems(checkout, evidence.artifacts, directory, full));
  others.push(...executableProblems(given.executables, artifacts));
  const kept = Object.keys(evidence.packages).map((name) => path.join(directory, "packages", name));
  others.push(
    ...(await packageProblems(kept, artifacts, configuration, scratch, full)),
    ...(await packageProblems(given.packages, artifacts, configuration, scratch, false)),
  );
  const ofRun = Object.values(evidence.packages);
  for (const file of ofRun.length > 0 ? given.packages : []) {
    if (!ofRun.includes(fileHash(file))) others.push(`${file} is no package of the run`);
  }

  const suites = {};
  for (const name of Object.keys(evidence.suites)) {
    const suite = configuration.suites[name];
    if (suite?.needs.every((need) => artifacts[need])) suites[name] = suite;
    else problems.push(`stale evidence: this source cannot run the suite ${name}`);
  }
  const reports = path.join(scratch, "reports");
  fs.mkdirSync(reports);
  const ran = await runSuites(checkout, suites, {
    artifacts,
    directory: again,
    reports,
    filter: evidence.filter,
    withControls: replacements.some(({ runner }) => runner === "nextest"),
    full,
  });
  const failed = [];
  const before = {};
  for (const [name, { command, report, control, passed, ...tested }] of Object.entries(
    ran.results,
  )) {
    if (!passed) failed.push(`the suite ${name} fails for this source`);
    const suite = evidence.suites[name];
    if (!same([suite.command, suite.report, suite.control], [command, report, control])) {
      problems.push(`stale evidence: the suite ${name} is another command`);
    }
    before[name] = { ...tested, report: suite.report, control: suite.control };
  }
  if ((await sourceOf(checkout, scratch)).tree !== source.tree) {
    stop("no evidence: the run changed its own source");
  }

  // Nextest names each run anew, so the saved rows can only be those of the saved reports. Only the
  // fresh reports earn credit.
  const project = await projectOf(source, scratch, given.mara, Object.keys(suites).length > 0);
  const { everyTest } = ran;
  const earlier = await judge(
    project,
    evidence,
    {
      tests,
      isValid,
      reports: directory,
      results: before,
      everyTest,
      replacements,
      problems: [
        ...ofTests,
        ...Object.keys(before)
          .filter((name) => !evidence.suites[name].passed)
          .map((name) => `the suite ${name} failed`),
      ],
    },
    path.join(scratch, "saved-rows"),
  );
  for (const name of fs.readdirSync(earlier.rows)) {
    const file = path.join(directory, name);
    if (!fs.existsSync(file)) stop(`no evidence: ${name} is missing`);
    if (fileHash(file) !== fileHash(path.join(earlier.rows, name))) {
      problems.push(`${name} has other rows than the saved reports give for this source`);
    }
  }
  const judged = await judge(
    project,
    evidence,
    {
      tests,
      isValid,
      reports,
      results: ran.results,
      everyTest,
      replacements,
      problems: [...ofTests, ...failed],
    },
    path.join(scratch, "rows"),
  );
  for (const [name, fresh] of Object.entries(judged.suites)) {
    problems.push(...changedCases(name, earlier.suites[name], fresh));
  }
  judged.isStale = problems.length > 0 || !isValid;
  if (judged.isStale) {
    judged.contracts = judged.contracts?.map((contract) => ({ ...contract, proven: false }));
  }
  const all = [...problems, ...others, ...result.problems, ...earlier.problems];
  judged.problems = [...new Set([...all, ...judged.problems])];
  await requireUnchanged(source, scratch);
  if (!fs.existsSync(original) || !same(hashesOf(original), hashesOf(directory))) {
    stop("no evidence: the saved evidence changed during the check");
  }
  requireValid(original);
  report(evidence, judged, original);
}

const command = {
  allowPositionals: true,
  options: {
    mara: { type: "string", default: "mara" },
    artifact: { type: "string", multiple: true },
    package: { type: "string", multiple: true },
    filter: { type: "string" },
  },
};

/** Reads the arguments. A run has started before a wrong one ends it. */
async function argumentsOfRun() {
  if (parseArgs({ ...command, strict: false }).positionals[0] !== "check") await startAttempt();
  try {
    return parseArgs(command);
  } catch (error) {
    console.error(`blood-evidence: ${error.message}`);
    return process.exit(2);
  }
}

for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => process.exit(1));
// On disk and outside every checkout, as the store of a copy has to be.
const work = path.join(userCache, "mara-build", "blood-evidence");
fs.mkdirSync(work, { recursive: true });
const scratch = fs.mkdtempSync(path.join(work, "run-"));
process.on("exit", () => fs.rmSync(scratch, { recursive: true, force: true }));
try {
  const { values, positionals } = await argumentsOfRun();
  const given = givenFiles(values);
  if (positionals[0] === "check") {
    const directory = path.resolve(positionals[1] ?? savedDirectory);
    if (positionals.length > 2 || !fs.existsSync(path.join(directory, "run.json"))) {
      stop(`no evidence in ${directory}`);
    }
    requireValid(directory);
    await recheck(values, given, directory, scratch);
  } else await record(values, given, positionals, scratch);
} catch (error) {
  if (!(error instanceof Stop)) throw error;
  console.error(`blood-evidence: ${error.message}`);
  process.exitCode = 1;
}
