#!/usr/bin/env node
// Runs the Blood port's tests and builds in a disposable copy of this checkout's source, and keeps
// their reports with what they ran, as ADR-PORT-REPORTS in docs/distribution.mara.md decides.
//
//   blood-evidence.mjs            the full proof, which needs a clean Git tree and every part
//   blood-evidence.mjs <part>...  only these parts: partial evidence
//
// Parts: `tests` (the tests of the Blood packages), the artifacts `test`, `release`, `addon` and
// `browser`, and `suite:<name>`, a nextest suite of reference/blood-evidence.json that starts them.
//
//   --mara <file>             the `mara` that reads the reports, instead of the one on PATH
//   --artifact <name>=<file>  refuse the run unless this file has the bytes of the artifact it built
//   --package <tarball>       refuse the run unless this npm package holds the artifacts it built
//   --filter <expression>     only these nextest cases of the suites (partial evidence only)
//
// A relative file is one of the caller's directory, and a run only reads it.
//
// Each run has a new Blood store for its new copy. A store belongs to the checkout that made it: used
// from another one, Blood reads the source of the first, and only a warning tells.
//
// It writes a new directory in target/blood-evidence/, prints its name, and exits 1 if anything named
// is missing, failed or of another source. It neither reads nor changes the evidence of other runs, so
// only what a run itself ran counts (ADR-TEST-EVIDENCE). To check a source again, run it again.
//
// reference/blood-checks.tsv and the tables of reference/blood-checks/ name the checks that replace
// each contract of .audit/blood-contracts.tsv. Only a full run without a problem proves the port, and
// only its result.json is `complete`.

import { randomUUID } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import {
  artifactKinds,
  artifactNames,
  contractColumns,
  contractResults,
  coverageProblems,
  executionOf,
  identityOf,
  linkOf,
  placedRows,
  readTable,
  replacementColumns,
  reportFaults,
  reportProblems,
  rowProblems,
  sourceProblems,
  suiteProblems,
} from "./blood-checks.mjs";
import { prepareCargo } from "./blood-cargo.mjs";
import {
  Stop,
  copyOf,
  environment,
  fileHash,
  git,
  ownFile,
  readJson,
  root,
  run,
  sha256,
  sourceOf,
  stop,
} from "./blood-process.mjs";
import { prepareSouffle, runSuites } from "./blood-suites.mjs";

const configurationFile = "reference/blood-evidence.json";
const replacementsFile = "reference/blood-checks.tsv";
const replacementsDirectory = "reference/blood-checks";
const contractsFile = ".audit/blood-contracts.tsv";
const savedDirectory = path.join(root, "target", "blood-evidence");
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
    // The wrapper knows its own command by the first argument.
    const [command, ...rest] = args;
    const { stdout } = await this.run(
      command === "program" ? [command, ...rest, "--json"] : ["--json", ...args],
      options,
    );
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
  async build(name, { program, module }, directory) {
    const { options, file } = artifactKinds[name];
    const output = path.join(directory, name, file);
    fs.mkdirSync(path.dirname(output), { recursive: true });
    // The executable of the port is linked by `scripts/blood program`, and other artifacts by Blood.
    const command =
      program === undefined ? ["build", ...options, module] : ["program", program, ...options];
    const { value } = await this.json([...command, "-o", output], { statuses: null });
    if (value.ok !== true || !fs.existsSync(output)) {
      const why = value.message ?? value.error ?? JSON.stringify(value.diagnostics ?? value);
      stop(`cannot build the artifact ${name}: ${why}`);
    }
    return {
      file: path.join("artifacts", name, file),
      build: command,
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

const isRecord = (value) => typeof value === "object" && value !== null && !Array.isArray(value);
const moduleName = /^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$/;
// Also the name of files in the evidence.
const suiteName = /^[a-z][a-z0-9-]*$/;

/**
 * The configuration of a source, checked, because a misread one would leave out a part. No setting
 * is an argument of a command: each has its own values, and this script writes all arguments.
 */
function configurationOf(checkout) {
  const file = path.join(checkout, configurationFile);
  if (!fs.existsSync(file)) stop(`no ${configurationFile}`);
  const configuration = readJson(file);
  const wrong = (why) => stop(`${configurationFile}: ${why}`);
  const requireKeys = (value, keys, what) => {
    if (!isRecord(value)) wrong(`${what} is no object`);
    const unknown = Object.keys(value).filter((key) => !keys.includes(key));
    if (unknown.length > 0) wrong(`${what} has no setting \`${unknown.join("`, `")}\``);
  };
  if (configuration?.format_version !== 1) wrong("`format_version` is not 1");
  requireKeys(configuration, ["format_version", "artifacts", "suites"], "the file");
  const { artifacts, suites } = configuration;
  if (!same(Object.keys(artifacts ?? {}).sort(), [...artifactNames].sort())) {
    wrong(`\`artifacts\` does not name exactly ${artifactNames.join(", ")}`);
  }
  for (const [name, artifact] of Object.entries(artifacts)) {
    if (artifact === null) continue;
    requireKeys(artifact, ["program", "module"], `the artifact ${name}`);
    const { program, module } = artifact;
    const isProgram = ["debug", "release"].includes(program) && ["test", "release"].includes(name);
    const isModule = typeof module === "string" && moduleName.test(module);
    if (Object.keys(artifact).length !== 1 || !(isProgram || isModule)) {
      wrong(`the artifact ${name} is neither a \`program\` nor a \`module\``);
    }
  }
  if (!isRecord(suites)) wrong("no `suites`");
  for (const [name, suite] of Object.entries(suites)) {
    if (!suiteName.test(name)) wrong(`${JSON.stringify(name)} is no name of a suite`);
    requireKeys(suite, ["needs", "filter", "ignored"], `the suite ${name}`);
    const { needs, filter, ignored } = suite;
    const [executable, ...modules] = Array.isArray(needs) ? needs : [];
    // MARA_BIN selects one executable, so a second one would replace the first.
    if (
      !["test", "release"].includes(executable) ||
      !modules.every((need) => ["addon", "browser"].includes(need)) ||
      new Set(modules).size !== modules.length
    ) {
      wrong(`\`needs\` of the suite ${name} is not one executable, then addon or browser`);
    }
    if (typeof filter !== "string") wrong(`the suite ${name} needs a \`filter\``);
    if (!["only", "all", undefined].includes(ignored)) {
      wrong(`\`ignored\` of the suite ${name} is neither only nor all`);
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

/** Why `executables` are not the artifacts that this source builds. */
const executableProblems = (executables, artifacts) =>
  executables
    .filter(({ name, file }) => fileHash(file) !== artifacts[name].sha256)
    .map(({ name, file }) => `${file} is not the artifact ${name} that this source builds`);

/** Why the files of `packages` are not the artifacts of this run. */
async function packageProblems(packages, artifacts, configuration, scratch, complete) {
  const problems = [];
  const found = new Set();
  for (const tarball of packages) {
    let holdsArtifact = false;
    const directory = fs.realpathSync(fs.mkdtempSync(path.join(scratch, "package-")));
    await run("tar", ["-xzf", tarball, "-C", directory]);
    for (const name of artifactNames) {
      const { packaged } = artifactKinds[name];
      if (packaged === undefined || configuration.artifacts[name] === null) continue;
      const file = path.join(directory, "package", packaged);
      if (!fs.existsSync(file)) continue;
      holdsArtifact = true;
      // The bytes at the end of a link are not in the package, and npm installs no link.
      const { nlink } = fs.lstatSync(file);
      if (fs.realpathSync(file) !== file || !fs.statSync(file).isFile() || nlink !== 1) {
        problems.push(`${path.basename(tarball)} holds ${packaged} as no regular file of its own`);
        continue;
      }
      found.add(name);
      if (artifacts[name] === undefined) {
        problems.push(`${path.basename(tarball)} holds ${packaged}, which this run did not build`);
      } else if (fileHash(file) !== artifacts[name].sha256) {
        problems.push(`${path.basename(tarball)} holds another ${packaged} than this run built`);
      }
    }
    if (!holdsArtifact) problems.push(`${path.basename(tarball)} holds no artifact`);
  }
  if (complete) {
    for (const name of artifactNames.filter((name) => name !== "test" && !found.has(name))) {
      problems.push(`no package holds the artifact ${name}: name it with --package`);
    }
  }
  return problems;
}

/** A copy of `source` that Mara reads: with the Blood sources indexed, and what `cargo` says of it. */
async function projectOf(source, scratch, mara, cargo) {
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
    fs.writeFileSync(ownFile(directory, configuration), narrowed);
  }

  const metadata = path.join(scratch, "metadata.json");
  if (cargo !== undefined) fs.writeFileSync(metadata, await cargo.metadata(directory, "--no-deps"));
  return { directory, sources, metadata, mara };
}

/**
 * Has Mara match the reports of `ran` with the tests of `project`, and judges the result. `ran` has
 * the reports in `directory`, which also gets the rows: `tests` of Blood, and those of the suites in
 * `results`. Its `problems` say why these are not of a run that passed. Without `isValid`, Blood's
 * report is not of this source, and none of its cases counts.
 */
async function judge(project, evidence, ran, directory) {
  const { label } = evidence;
  const full = evidence.requested === "full";
  const read = async (name, args) => {
    const output = path.join(directory, `${name}.json`);
    const command = ["--no-daemon", ...args, "--output", output];
    await run(project.mara, command, { cwd: project.directory });
    return readJson(output);
  };

  const cases = [];
  const problems = [...ran.problems];
  const hasTests = ran.tests !== undefined && ran.isValid;
  if (hasTests) {
    const named = project.sources.flatMap((file) => ["--source", file]);
    const args = [
      path.join(directory, ran.tests),
      "--reporter",
      "blood",
      ...named,
      "--candidate",
      label,
    ];
    cases.push(...(await read("cases-blood", ["results", "read", ...args])));
  }
  const unreached = new Map();
  const reached = {
    absent: "does not run the artifact",
    substitute: "passes on a substitute that answers nothing",
  };
  const nextest = ["--reporter", "nextest", "--cargo-metadata", project.metadata];
  const readSuite = (name, file) =>
    read(name, ["results", "read", path.join(directory, file), ...nextest, "--candidate", label]);
  for (const [name, { report, controls, enabled }] of Object.entries(ran.results)) {
    const rows = await readSuite(`cases-${name}`, report);
    cases.push(...rows);
    problems.push(...suiteProblems(name, enabled, rows));
    for (const { kind, report: file, enabled: tests } of controls) {
      const without = await readSuite(`${kind}-${name}`, file);
      problems.push(...suiteProblems(`${name} with ${kind} artifacts`, tests, without));
      for (const [, , test, , result] of without) {
        if (result === "pass") unreached.set(test, reached[kind]);
      }
    }
  }
  if (ran.everyTest !== undefined) problems.push(...coverageProblems(ran.everyTest, ran.results));
  const all = path.join(directory, "cases.json");
  writeJson(all, cases);

  const inputs = ["--input", `candidate=${label}`, "--input", `test_case=@${all}`];
  // A failed run was to have every case, but its reports can lack some (ADR-TEST-EVIDENCE).
  if (full && problems.length === 0) inputs.push("--complete", "test_case");
  const query = (kind, name) => read(name, ["query", kind, name, ...inputs]);
  const [rows, links, unmatched] = await Promise.all([
    query("view", "test-execution").then((all) => all.map(executionOf)),
    query("view", "test-results").then((all) => all.map(linkOf)),
    query("execute", "unmatched-cases"),
  ]);
  const builds = [
    ...Object.values(ran.results).map(({ places, enabled }) => ({ places, ran: enabled })),
    ...Object.values(ran.everyTest ?? {}).map(({ places }) => ({ places })),
  ];
  const execution = placedRows(rows, builds);
  problems.push(
    ...rowProblems({ execution, unmatched, ranBloodTests: hasTests, complete: full, links }),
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
    writeJson(path.join(directory, "contracts.json"), contracts.results);
    const unproven = contracts.results.filter(({ proven }) => !proven);
    if (full) {
      problems.push(...unproven.map(({ contract, why }) => `unproven: ${contract}: ${why}`));
    }
  } else if (full) {
    problems.push(`no contract list: ${contractsFile} is missing`);
  }
  return { problems, execution, contracts: contracts?.results };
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
  const isFull = evidence.requested === "full";
  if (problems.length > 0) {
    const what = isFull ? "full proof: every part was requested" : "run";
    console.log(`FAILED ${what}. It does not prove the port.`);
  } else if (isFull) console.log("Parts: all of the full proof");
  if (!isFull) {
    console.log(
      `PARTIAL evidence, only of ${evidence.parts.join(", ")}. It does not prove the port.`,
    );
  }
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

/** Stops unless the source and the artifacts are still those that the evidence names. */
async function requireUnchanged({ source, generated, artifacts }, blood, directory, scratch) {
  for (const [name, { file, sha256: hash }] of Object.entries(artifacts)) {
    if (fileHash(path.join(directory, file)) !== hash) stop(`the artifact ${name} changed`);
  }
  if (
    (await sourceOf(blood.checkout, scratch)).tree !== source.tree ||
    !same(await blood.generated(), generated)
  ) {
    stop("no evidence: the run changed its own source");
  }
  if (!same(await sourceOf(root, scratch), source)) {
    stop("no evidence: the source changed during the run");
  }
}

/**
 * Stops if a run cannot keep to `checkout`, a new copy of the source, or to its settings. The build
 * scripts, npm, Mara and Blood write there too, so no link may lead them elsewhere.
 */
async function requireOwnSource(checkout) {
  const own = `${fs.realpathSync(checkout)}${path.sep}`;
  for (const name of (await git(checkout, ["ls-files", "-z"])).split("\0").filter(Boolean)) {
    const file = path.join(checkout, name);
    if (/(^|\/)\.cargo(\/config(\.toml)?)?$/.test(name)) {
      stop(`no evidence: a run does not read ${name}, so the source may not depend on it`);
    }
    if (!fs.lstatSync(file).isSymbolicLink()) continue;
    if (!fs.existsSync(file) || !fs.realpathSync(file).startsWith(own)) {
      stop(`no evidence: the link ${name} does not lead to a file of the source`);
    }
  }
  if (fs.existsSync(path.join(checkout, "target"))) {
    stop("no evidence: the source holds `target`, where the run builds");
  }
}

/** Makes the directory of all evidence, before a long run would fail for want of it. */
function prepareSaved() {
  try {
    fs.mkdirSync(savedDirectory, { recursive: true });
  } catch (error) {
    stop(`cannot save evidence: ${error.message}`);
  }
}

/** Copies `directory` to a new one of its own, which has its name only when it is whole. */
async function saveEvidence(directory) {
  const name = `${new Date().toISOString().replace(/[:.]/g, "-")}-${randomUUID()}`;
  const saved = path.join(savedDirectory, name);
  const partial = `${saved}.partial`;
  fs.mkdirSync(partial);
  // Also when a signal ends the run.
  process.on("exit", () => fs.rmSync(partial, { recursive: true, force: true }));
  await run("cp", ["-a", "--reflink=auto", `${directory}/.`, partial]);
  fs.renameSync(partial, saved);
  return saved;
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
  await requireOwnSource(checkout);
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
  for (const { name } of given.executables) {
    if (!wanted.includes(name)) stop(`--artifact ${name}: this run builds no such artifact`);
  }
  const undefinedArtifacts = wanted.filter((name) => configuration.artifacts[name] === null);
  if (undefinedArtifacts.length > 0) {
    stop(`no evidence: ${configurationFile} has no build of ${undefinedArtifacts.join(", ")}`);
  }

  prepareSaved();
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
    if (fs.existsSync(path.join(checkout, "souffle"))) await prepareSouffle(checkout);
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
  problems.push(...sourceProblems(artifacts));
  problems.push(...hookProblems(checkout, artifacts, directory, complete));
  problems.push(...executableProblems(given.executables, artifacts));
  const packages = given.packages.map((file) => {
    const copy = path.join(directory, "packages", path.basename(file));
    fs.mkdirSync(path.dirname(copy), { recursive: true });
    fs.copyFileSync(file, copy);
    evidence.packages[path.basename(file)] = fileHash(copy);
    return copy;
  });
  problems.push(...(await packageProblems(packages, artifacts, configuration, scratch, complete)));

  const hasSuites = suites.length > 0;
  let cargo;
  if (hasSuites || (complete && fs.existsSync(path.join(checkout, "Cargo.toml")))) {
    const own = path.join(scratch, "cargo");
    fs.mkdirSync(own);
    cargo = await prepareCargo(checkout, own);
  }
  const ran = await runSuites(
    checkout,
    Object.fromEntries(suites.map((name) => [name, configuration.suites[name]])),
    {
      cargo,
      artifacts,
      directory,
      filter: options.filter,
      credited: new Set(
        replacements.filter(({ runner }) => runner === "nextest").map((check) => check.case),
      ),
      full: complete,
    },
  );
  for (const [name, { command, report, controls, passed }] of Object.entries(ran.results)) {
    if (!passed) ofReports.push(`the suite ${name} failed`);
    const hashOf = (file) => fileHash(path.join(directory, file));
    evidence.suites[name] = {
      report,
      command,
      passed,
      report_sha256: hashOf(report),
      controls: controls.map(({ kind, report: file }) => ({
        kind,
        report: file,
        report_sha256: hashOf(file),
      })),
    };
  }

  evidence.label = labelOf(evidence);
  const project = await projectOf(source, scratch, given.mara, hasSuites ? cargo : undefined);
  const judged = await judge(
    project,
    evidence,
    { ...ran, tests: evidence.tests?.report, replacements, isValid, problems: ofReports },
    directory,
  );
  await requireUnchanged(evidence, blood, directory, scratch);
  judged.problems.unshift(...problems);
  const passed = judged.problems.length === 0;
  writeJson(path.join(directory, "run.json"), evidence);
  writeJson(path.join(directory, "result.json"), {
    mara: version,
    passed,
    complete: complete && passed,
    problems: judged.problems,
  });
  report(evidence, judged, await saveEvidence(directory));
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

/** Reads the arguments. */
function argumentsOfRun() {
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
  const { values, positionals } = argumentsOfRun();
  await record(values, givenFiles(values), positionals, scratch);
} catch (error) {
  if (!(error instanceof Stop)) throw error;
  console.error(`blood-evidence: ${error.message}`);
  process.exitCode = 1;
}
