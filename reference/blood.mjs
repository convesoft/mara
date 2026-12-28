// Checks the Blood workspace in blood/ and the script that runs it (docs/distribution.mara.md,
// ADR-PORT-BASELINE and ADR-PORT-HOOKS), on disposable copies with stores of their own.
//
//   dev verify blood
//
// The tests in blood/ prove what the code answers. This proves that they run on the sources of
// their own checkout, with the pinned compiler, packages and version, also from a warm store and
// beside another run, that the release program holds no test hook, and that the texts it embeds are
// those of the Rust program. Each check has a control that must fail. It prints one JSON array with a row {id, expected, actual} for each check and exits as
// `dev verify cli` does. The first run downloads one package of Blood.
//
// @mara verifies ADR-PORT-BASELINE
// @mara verifies ADR-PORT-HOOKS
// @mara verifies ADR-GUIDE-IN-BINARY
// @mara verifies REQ-AGENT-GUIDE

import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { copyWorkspace, inputsOf } from "./blood-workspace.mjs";
import { checkout } from "./support.mjs";

/** The compiler that ADR-PORT-BASELINE names, and the commit of its release. */
const PIN = "0.0.25";
const UPSTREAM = "427981f4d5a53da52eaa1f70b75170bd23c2de46";
const DEADLINE = 300_000;
const ROWS = path.join(checkout, "target/verify/blood.json");
const DEBUG = ["build", "mara.debug.main", "--dev", "-o", "../debug-mara"];
const RELEASE = ["build", "mara.main", "--release", "-o", "../release-mara"];

/** What scripts/blood generates from the texts of the Rust program. */
const RESOURCES = "blood/mara/resources.blood";

/** Runs `file` to its end, whatever its status, with `input` on stdin. */
function run(file, args, options, input) {
  return new Promise((resolve, reject) => {
    const settings = { timeout: DEADLINE, maxBuffer: 2 ** 28, ...options };
    const child = execFile(file, args, settings, (error, stdout, stderr) => {
      if (error && typeof error.code !== "number") reject(error);
      else resolve({ status: error?.code ?? 0, stdout, stderr });
    });
    child.stdin.end(input);
  });
}

/** A copy of the inputs of the Blood workspace in a checkout, by default this one. */
class Copy {
  constructor(scratch, name, from = checkout) {
    this.root = path.join(scratch, name);
    this.scratch = scratch;
    this.rows = [];
    // A cache of its own, so that no store or verdict of this checkout is used.
    this.env = { ...process.env, XDG_CACHE_HOME: path.join(scratch, "cache") };
    // Blood keeps its packages below that directory too. Those are checked by their hash.
    this.env.BLOOD_PKG_CACHE ??= path.join(
      process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"),
      "blood/v1/pkgs",
    );
    copyWorkspace(from, this.root);
  }

  /** Records a check and explains a mismatch. */
  row(id, expected, actual) {
    this.rows.push({ id, expected, actual });
    if (JSON.stringify(expected) !== JSON.stringify(actual))
      console.error(
        `${id}\n  expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
      );
  }

  file(name) {
    return path.join(this.root, name);
  }

  blood(args, env = {}) {
    return run(this.file("scripts/blood"), args, {
      cwd: this.root,
      env: { ...this.env, ...env },
    });
  }

  /** The report of `blood test` on `targets`, or on the whole workspace, and its exit status. */
  async test(targets = [], env = {}) {
    const { status, stdout, stderr } = await this.blood(["--json", "test", ...targets], env);
    try {
      return { ...JSON.parse(stdout), status };
    } catch {
      throw new Error(`scripts/blood --json test printed no JSON: ${stdout}${stderr}`);
    }
  }

  async build(args, env) {
    const { status, stdout, stderr } = await this.blood(args, env);
    if (status !== 0) throw new Error(`scripts/blood ${args.join(" ")}: ${stdout}${stderr}`);
    return this.file(args.at(-1).replace("../", ""));
  }

  /** A name for code of a check, which no path and no text of the workspace holds yet. */
  fresh() {
    const files = inputsOf(this.root);
    const held = files.map((file) => `${file}\n${fs.readFileSync(this.file(file), "utf8")}`);
    for (let index = 0; ; index += 1) {
      const name = `verify_probe_${index}`;
      if (!held.some((text) => text.includes(name))) return name;
    }
  }

  /** Writes a file that the workspace does not have. */
  add(name, text) {
    fs.writeFileSync(this.file(name), text, { flag: "wx" });
  }

  /** Replaces the only occurrence of `from`, and returns a function that takes it back. */
  edit(name, from, to) {
    const before = fs.readFileSync(this.file(name), "utf8");
    if (before.split(from).length !== 2)
      throw new Error(`${name} does not hold ${JSON.stringify(from)} once`);
    fs.writeFileSync(
      this.file(name),
      before.replace(from, () => to),
    );
    return () => fs.writeFileSync(this.file(name), before);
  }
}

/** The tests of the engine's version line. */
const VERSION_TESTS = ["engine/version_tests.blood"];
/**
 * The files whose tests must all stay pure, so that Blood caches their verdicts, and how many tests
 * they hold at least. Tests of hosts belong in other files, because they run each time.
 */
const PURE_TESTS = [
  ...VERSION_TESTS,
  "mara/guide_tests.blood",
  "mara/hooks_tests.blood",
  "mara/program_tests.blood",
  "mara/resources_tests.blood",
];
const PURE_COUNT = 12;
const VERSION_TEST = "engine.the version line is one line with the name and the release";

const pick = (object, ...keys) => Object.fromEntries(keys.map((key) => [key, object[key]]));
const counts = (report) => pick(report, "status", "executed", "cached", "failed", "refused");
/** What became of the test that a change to the version line must break. */
function versionTest({ choices, status }) {
  const found = choices.find(({ name }) => name === VERSION_TEST);
  if (!found) throw new Error(`no test has the name ${VERSION_TEST}`);
  return { status, cached: found.cached, stop: found.observation?.stop };
}
const COLD = ["status", "failed", "refused", "skipped", "executed", "cached"];
const UNPORTED = "mara: this build in Blood answers only `mara --version`";
const BROKEN = { status: 1, cached: false, stop: "Failed" };

/** Whether a run refused with `message` on stderr. */
const refusal = ({ status, stdout, stderr }, message) => ({
  refused: status !== 0,
  says: (stdout + stderr).includes(message),
});
const REFUSED = { refused: true, says: true };

const names = ({ choices }) => choices.map(({ name }) => name).sort();

/** The version of the workspace in Cargo.toml. */
const VERSION = /^\[workspace\.package\]\nversion = "([^"]+)"$/m;

/** The variables of test hooks that a program names. */
const hooksIn = (file) =>
  [...new Set(fs.readFileSync(file, "latin1").match(/MARA_TEST_[A-Z_]*/g))].sort();

/** What a run of the whole workspace from its warm store must give for the tests of `before`. */
const warmed = (before) => ({
  status: 0,
  failed: 0,
  refused: 0,
  skipped: 0,
  omitted: 0,
  passed: before.picked,
  sameTests: true,
  enoughPure: true,
  uncachedPure: [],
});

/** Whether most verdicts of a warm run come from the store. */
const mostCached = ({ cached, picked }) => cached * 2 > picked;

/**
 * Runs the unchanged workspace again after the run `before`. Gives what `warmed` expects of it, and
 * its report.
 */
async function warmRun(copy, before) {
  const warm = await copy.test();
  // Blood reports no file for a test, so a run of the pure files alone names theirs.
  const pure = names(await copy.test(PURE_TESTS));
  const kept = new Set(names({ choices: warm.choices.filter(({ cached }) => cached) }));
  const kinds = {
    ...pick(warm, "status", "failed", "refused", "skipped", "omitted", "passed"),
    sameTests: JSON.stringify(names(warm)) === JSON.stringify(names(before)),
    enoughPure: pure.length >= PURE_COUNT,
    uncachedPure: pure.filter((name) => !kept.has(name)),
  };
  return { kinds, warm };
}

async function checkStore(copy) {
  const { scratch } = copy;
  // The whole workspace, from an empty store and then from its own.
  const cold = await copy.test();
  if (!cold.picked) throw new Error("the workspace has no test");
  copy.row(
    "store/cold",
    { status: 0, failed: 0, refused: 0, skipped: 0, executed: cold.picked, cached: 0 },
    pick(cold, ...COLD),
  );
  // Of the tests that the workspace has, without those that this file adds below.
  const own = await warmRun(copy, cold);
  copy.row(
    "store/warm",
    { ...warmed(cold), mostCached: true },
    { ...own.kinds, mostCached: mostCached(own.warm) },
  );
  // Nothing of the version tests runs again until their source changes.
  const versions = await copy.test(VERSION_TESTS);
  const cached = { status: 0, executed: 0, cached: versions.picked, failed: 0, refused: 0 };
  copy.row("store/warm-version", cached, counts(versions));

  // The changed test must run and fail, although the store holds its verdict.
  const restore = copy.edit("blood/engine/version.blood", '"mara $', '"Mara $');
  copy.row("store/changed-source", BROKEN, versionTest(await copy.test(VERSION_TESTS)));
  const edited = await run(await copy.build(RELEASE), ["--version"]);
  copy.row("store/changed-program", "Mara", edited.stdout.split(" ")[0]);
  restore();
  copy.row("store/restored-source", cached, counts(await copy.test(VERSION_TESTS)));

  // A new test of the host runs each time. However many the workspace has, it changes no other
  // verdict of the warm store.
  const title = copy.fresh();
  const hostTest = `mara.${title}`;
  const probe = `blood/mara/${title}_tests.blood`;
  copy.add(
    probe,
    `namespace mara

test "${title}" {
    provide { std.sys.Host } { assert std.sys.Env.var("PATH") is .Some(_) }
}
`,
  );
  const grown = await copy.test();
  const ran = ({ choices }) => names({ choices: choices.filter(({ cached }) => !cached) });
  const beside = await warmRun(copy, grown);
  copy.row(
    "store/host-test-added",
    { ...warmed(grown), ran: [...ran(own.warm), hostTest].sort() },
    { ...beside.kinds, ran: ran(beside.warm) },
  );
  const added = (await copy.test([path.relative("blood", probe)])).choices;
  copy.row(
    "store/host-test-runs",
    [{ name: hostTest, cached: false }],
    added.map((choice) => pick(choice, "name", "cached")),
  );
  fs.rmSync(copy.file(probe));
  // The control: a test of a pure file that reads the host still passes, but is found.
  const hooks = "blood/mara/hooks_tests.blood";
  const [opening, pureTitle] = fs.readFileSync(copy.file(hooks), "utf8").match(/^test "(.*)" \{$/m);
  const effect = 'provide { std.sys.Host } { assert std.sys.Env.var("PATH") is .Some(_) }';
  const pureAgain = copy.edit(hooks, opening, `${opening}\n    ${effect}`);
  const impure = await copy.test();
  copy.row(
    "store/effect-is-found",
    { passed: cold.picked, uncachedPure: [`mara.${pureTitle}`] },
    pick((await warmRun(copy, impure)).kinds, "passed", "uncachedPure"),
  );
  pureAgain();

  // The compiler of the pin, whatever the caller selected.
  for (const other of ["local", "0.0.0"]) {
    const answer = await copy.test(VERSION_TESTS, { BLOOD_TOOLCHAIN: other });
    copy.row(
      `compiler/inherited-${other}`,
      { ...cached, compiler: cold.compiler_hash },
      { ...counts(answer), compiler: answer.compiler_hash },
    );
  }

  // A second checkout must test its own sources, also when it has the caller's store in its
  // environment.
  const second = new Copy(scratch, "second");
  second.edit("blood/engine/version.blood", '"mara $', '"Mara $');
  const stores = path.join(copy.env.XDG_CACHE_HOME, "mara-build/blood", PIN);
  const [first] = fs.readdirSync(stores);
  const inherited = { BLOOD_DB: path.join(stores, first, "db") };
  const foreign = await second.test(VERSION_TESTS, inherited);
  copy.row("store/other-checkout", BROKEN, versionTest(foreign));
  const claimed = path.join(stores, first, "checkout");
  const owner = fs.readFileSync(claimed);
  fs.writeFileSync(claimed, `${second.root}\n`);
  copy.row("store/claimed-by-another", REFUSED, refusal(await copy.blood(["test"]), "belongs to"));
  fs.writeFileSync(claimed, owner);
  copy.row(
    "store/chosen-by-caller",
    REFUSED,
    refusal(await copy.blood(["--db", "x", "test"]), "is fixed"),
  );

  // First runs at once share one store. The one of another checkout stays, even of a deleted one.
  fs.rmSync(second.root, { recursive: true });
  const third = new Copy(scratch, "third");
  third.env = copy.env;
  const runs = Array.from({ length: 8 }, () => third.blood(["--version"]));
  const statuses = (await Promise.all(runs)).map(({ status }) => status);
  copy.row("store/first-runs-at-once", Array(8).fill(0), statuses);
  const kept = fs.readdirSync(stores).map((name) => {
    return fs.readFileSync(path.join(stores, name, "checkout"), "utf8").trim();
  });
  copy.row("store/others-stay", [copy.root, second.root, third.root].sort(), kept.sort());
}

/** Builds both programs at once, as `dev blood build` and `dev blood release` in two terminals. */
async function buildTogether(copy) {
  const programs = { debug: DEBUG, release: RELEASE };
  const runs = Object.entries(programs).map(async ([name, args]) => {
    const { status, stderr } = await copy.blood(args);
    if (status !== 0) return [name, { status, stderr }];
    const file = copy.file(args.at(-1).replace("../", ""));
    const { stdout } = await run(file, ["--version"], { cwd: copy.scratch });
    return [name, { status, stdout, hooks: hooksIn(file).length > 0 }];
  });
  return Object.fromEntries(await Promise.all(runs));
}

async function checkTurns(copy) {
  // Each time from an empty store, where a second run would end the first.
  const [, version] = fs.readFileSync(copy.file("Cargo.toml"), "utf8").match(VERSION);
  const built = { status: 0, stdout: `mara ${version}\n` };
  const both = { debug: { ...built, hooks: true }, release: { ...built, hooks: false } };
  // Another checkout of the same user, so below the same cache.
  const other = new Copy(copy.scratch, "second");
  copy.row("turns/cold-builds", both, await buildTogether(copy));
  copy.row("turns/cold-builds-again", both, await buildTogether(other));

  // While a run has the turn of this checkout, another waits, but not in another checkout.
  const stores = path.join(copy.env.XDG_CACHE_HOME, "mara-build/blood", PIN);
  const owned = fs
    .readdirSync(stores)
    .map((name) => path.join(stores, name, "checkout"))
    .find((file) => fs.readFileSync(file, "utf8") === `${copy.root}\n`);
  const holding = ["--no-fork", owned, "sh", "-c", "echo; read -r _"];
  const holder = spawn("flock", holding, { stdio: ["pipe", "pipe", "inherit"] });
  const gone = once(holder, "exit");
  try {
    if (!(await Promise.race([once(holder.stdout, "data"), gone.then(() => null)])))
      throw new Error("cannot take the turn of a checkout");
    let ended = false;
    const waiting = copy.test(VERSION_TESTS).finally(() => (ended = true));
    // Awaited below. Until then, a failure of another run must not leave this one unhandled.
    waiting.catch(() => {});
    const elsewhere = (await other.test(VERSION_TESTS)).status;
    const asked = (await copy.blood(["--version"])).status;
    const held = { elsewhere, asked, ended };
    holder.stdin.end();
    const { status } = await waiting;
    copy.row(
      "turns/one-checkout",
      { elsewhere: 0, asked: 0, ended: false, status: 0 },
      { ...held, status },
    );
  } finally {
    holder.stdin.end();
    await gone;
  }
}

/** Checks the copies themselves, made from `source` as the others are from this checkout. */
async function checkInputs(source) {
  const { scratch } = source;
  /** Adds `length` tests of the host in a file of their own, and returns its name. */
  const addHostTests = (length) => {
    const name = source.fresh();
    const file = `blood/mara/${name}_tests.blood`;
    const hostTest = (_, index) => `
test "${name} ${index}" {
    provide { std.sys.Host } { assert std.sys.Env.var("PATH") is .Some(_) }
}
`;
    source.add(file, `namespace mara\n${Array.from({ length }, hostTest).join("")}`);
    return file;
  };
  // The workspace may already have a file with the name that a check would choose.
  const existing = addHostTests(1);
  const kept = fs.readFileSync(source.file(existing), "utf8");
  // As many tests of the host as the workspace has tests, in a file that Git ignores.
  const { picked } = await source.test();
  const ignored = addHostTests(picked);
  source.row(
    "inputs/existing-file",
    { another: true, unchanged: true },
    {
      another: ignored !== existing,
      unchanged: fs.readFileSync(source.file(existing), "utf8") === kept,
    },
  );
  // A hook of Git can name another repository in the environment.
  const own = Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"));
  const options = { cwd: source.root, env: Object.fromEntries(own) };
  await run("git", ["init", "--quiet"], options);
  fs.appendFileSync(source.file(".git/info/exclude"), `\n/${ignored}\n`);
  const { status } = await run("git", ["check-ignore", "--quiet", ignored], options);
  if (status !== 0) throw new Error(`Git does not ignore ${ignored}`);
  // Another repository beside the members, with a link that nothing here reads.
  const unrelated = `blood/${source.fresh()}`;
  fs.mkdirSync(source.file(unrelated));
  fs.mkdirSync(source.file(`${unrelated}/.git`));
  fs.symlinkSync("nowhere", source.file(`${unrelated}/link`));

  const copy = new Copy(scratch, "second", source.root);
  const holds = (file) => fs.existsSync(copy.file(file));
  source.row(
    "inputs/copied",
    { ignored: true, generated: false, unrelated: false },
    {
      ignored: holds(ignored),
      generated: holds("blood/engine/release.blood") || holds(RESOURCES),
      unrelated: holds(unrelated),
    },
  );
  await copy.test();
  const warm = await copy.test();
  source.row(
    "inputs/ignored-tests",
    { status: 0, picked: picked * 2, mostCached: false },
    { ...pick(warm, "status", "picked"), mostCached: mostCached(warm) },
  );

  // A check that edits its copy must not reach a file outside through a link.
  const outside = path.join(scratch, "outside");
  const aside = path.join(scratch, "aside");
  const code = ["blood/engine/version.blood", '"mara $', '"Mara $'];
  const manifest = ["Cargo.toml", "[workspace.package]", "[workspace.changed]"];
  const relative = path.relative(source.file("blood/engine"), path.join(outside, code[0]));
  for (const [id, linked, to, edit] of [
    ["absolute-link", code[0], path.join(outside, code[0]), code],
    ["relative-link", code[0], relative, code],
    ["linked-directory", "blood/engine", path.join(outside, "blood/engine"), code],
    ["linked-manifest", "Cargo.toml", path.join(outside, "Cargo.toml"), manifest],
  ]) {
    const target = path.join(outside, edit[0]);
    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.copyFileSync(source.file(edit[0]), target);
    // Writing the same bytes again counts too.
    const state = () => [fs.readFileSync(target, "utf8"), fs.statSync(target).mtimeMs].join();
    const before = state();
    fs.renameSync(source.file(linked), aside);
    fs.symlinkSync(to, source.file(linked));
    let refused = "";
    try {
      new Copy(scratch, id, source.root).edit(...edit);
    } catch (error) {
      refused = error.message;
    }
    source.row(
      `inputs/${id}`,
      { refused: true, unchanged: true },
      { refused: refused.startsWith(`${linked} is a link`), unchanged: state() === before },
    );
    fs.unlinkSync(source.file(linked));
    fs.renameSync(aside, source.file(linked));
  }

  // The same for the source of a generated file, and for a directory above one.
  const catalog = "crates/mara/src/cli/code/catalog.toml";
  /** Why a copy of `source` is refused, and whether it wrote nothing. */
  const refused = (name) => {
    const to = path.join(scratch, name);
    try {
      copyWorkspace(source.root, to);
    } catch (error) {
      return { message: error.message, absent: !fs.existsSync(to) };
    }
    return { message: "", absent: false };
  };
  for (const [id, input, damage, message] of [
    ["linked-resource", catalog, (target) => fs.symlinkSync(aside, target), "is a link"],
    ["linked-parent", "crates/mara/src", (target) => fs.symlinkSync(aside, target), "is a link"],
    [
      "linked-templates",
      "crates/mara/templates",
      (target) => fs.symlinkSync(aside, target),
      "is a link",
    ],
    ["special-file", "queries/go/tests.scm", (target) => run("mkfifo", [target], {}), "is a link"],
    ["missing-resource", catalog, () => {}, "is missing"],
  ]) {
    const target = source.file(input);
    fs.renameSync(target, aside);
    await damage(target);
    const { message: why, absent } = refused(id);
    source.row(
      `inputs/${id}`,
      { refused: true, absent: true },
      { refused: why.startsWith(`${input} ${message}`), absent },
    );
    fs.rmSync(target, { force: true });
    fs.renameSync(aside, target);
  }

  // A destination may hold other files. One with a file of the workspace, or with a link where the
  // copy would write, stays as it is.
  const kinds = {
    "other-files": (to) => fs.writeFileSync(path.join(to, "note"), "kept"),
    "existing-input": (to) => fs.writeFileSync(path.join(to, "Cargo.toml"), "kept"),
    "linked-destination": (to) =>
      fs.symlinkSync(path.join(scratch, "away"), path.join(to, "crates")),
  };
  fs.mkdirSync(path.join(scratch, "away"));
  for (const [id, prepare] of Object.entries(kinds)) {
    const to = path.join(scratch, id);
    fs.mkdirSync(to);
    prepare(to);
    const [held] = fs.readdirSync(to);
    const content = () => (held === "crates" ? "" : fs.readFileSync(path.join(to, held), "utf8"));
    const before = content();
    let copied = true;
    try {
      copyWorkspace(source.root, to);
    } catch {
      copied = false;
    }
    source.row(
      `inputs/to-${id}`,
      { copied: id === "other-files", kept: true, alone: id !== "other-files", away: [] },
      {
        copied,
        kept: content() === before,
        alone: fs.readdirSync(to).length === 1,
        away: fs.readdirSync(path.join(scratch, "away")),
      },
    );
  }

  // A copy takes no generated file, not even a stale one, and generates its own from its sources.
  const good = fs.readFileSync(source.file(RESOURCES), "utf8");
  const stale = good.replace("# Mara workflow", "# Stale");
  fs.writeFileSync(source.file(RESOURCES), stale);
  const again = new Copy(scratch, "again", source.root);
  const without = !fs.existsSync(again.file(RESOURCES));
  // Without a build: `--version` generates too.
  const generated = async () => {
    const { status } = await again.blood(["--version"]);
    return { status, text: fs.readFileSync(again.file(RESOURCES), "utf8") };
  };
  const first = await generated();
  fs.appendFileSync(again.file(catalog), "# changed\n");
  const changed = await generated();
  source.row(
    "inputs/regenerated-in-copy",
    { without: true, statuses: [0, 0], same: true, changed: true, source: true },
    {
      without,
      statuses: [first.status, changed.status],
      same: first.text === good,
      changed: changed.text !== good && changed.text.includes("# changed\\n"),
      source:
        fs.readFileSync(source.file(RESOURCES), "utf8") === stale &&
        !fs.readFileSync(source.file(catalog), "utf8").includes("# changed"),
    },
  );
}

async function checkCompiler(copy) {
  const pinned = fs.readFileSync(copy.file("blood/workspace.blood"), "utf8");
  copy.row("compiler/pin", PIN, pinned.match(/toolchain: "([^"]*)"/)?.[1]);
  const { stdout } = await copy.blood(["--version"]);
  copy.row("compiler/version", `blood ${PIN}`, stdout.match(/^blood \S+/)?.[0]);
  // As `dev` starts it, with a CDPATH that makes `cd` print, or go to the scripts/ of another place.
  const elsewhere = path.join(copy.scratch, "elsewhere");
  fs.mkdirSync(path.join(elsewhere, "scripts"), { recursive: true });
  const answers = [];
  for (const CDPATH of [".", elsewhere]) {
    const settings = { cwd: copy.root, env: { ...copy.env, CDPATH } };
    answers.push((await run("sh", ["-c", "scripts/blood --version"], settings)).stdout);
  }
  copy.row("compiler/inherited-cdpath", [stdout, stdout], answers);
  const restore = copy.edit("blood/workspace.blood", `"${PIN}"`, '"0.0.0"');
  // Neither may Blood download a compiler here.
  copy.row(
    "compiler/not-installed",
    REFUSED,
    refusal(await copy.blood(["test"], { BLOOD_TOOLCHAIN_AUTO: "0" }), "0.0.0"),
  );
  restore();
}

async function checkVersion(copy) {
  const cargo = fs.readFileSync(copy.file("Cargo.toml"), "utf8");
  const version = cargo.match(VERSION)?.[1];
  // An empty directory: the programs must not find the project of this checkout.
  const cwd = path.join(copy.scratch, "empty");
  fs.mkdirSync(cwd);
  const env = { HOME: cwd, TMPDIR: cwd, MARA_NO_DAEMON: "1" };
  const answer = (args, file) => run(file, args, { cwd, env });
  const printed = (text) => ({ status: 0, stdout: `mara ${text}\n`, stderr: "" });
  const [debug, release] = [await copy.build(DEBUG), await copy.build(RELEASE)];
  const rust = path.join(checkout, "target/debug/mara");
  copy.row("version/rust", printed(version), await answer(["--version"], rust));
  copy.row("version/debug", printed(version), await answer(["--version"], debug));
  copy.row("version/release", printed(version), await answer(["--version"], release));
  // The caller cannot select another CPU or the relocations that the glibc floor refuses.
  const bytes = fs.readFileSync(release);
  await copy.build(RELEASE, { BLOOD_CPU: "native", BLOOD_NO_RELR: "0" });
  copy.row("version/same-program", true, bytes.equals(fs.readFileSync(release)));
  // Both ignore a reader that is gone and a full disk.
  for (const [name, file] of Object.entries({ rust, release })) {
    // The reader ends long before the writer starts.
    const script = 'exec 3>&1; { sleep 0.5; "$0" --version; echo $? >&3; } | :';
    const { stdout } = await run("bash", ["-c", script, file]);
    copy.row(`version/closed-reader-${name}`, "0\n", stdout);
    const full = await run("bash", ["-c", '"$0" --version >/dev/full', file]);
    copy.row(`version/full-disk-${name}`, { status: 0, stdout: "", stderr: "" }, full);
  }
  // Rejected arguments give nothing on stdout that a caller could take for an answer.
  for (const args of [["--version", "--debug-stats"], ["--version=1"]]) {
    const { status, stdout } = await answer(args, release);
    copy.row(`version/refuses ${args.join(" ")}`, { status: 2, stdout: "" }, { status, stdout });
  }
  // What the port does not do yet it refuses in words of its own. Once it answers, it does so as
  // Rust. `dev verify cli` compares the rest.
  for (const args of [[], ["project", "validate"]]) {
    const ported = await answer(args, release);
    const unported =
      ported.status === 2 && ported.stdout === "" && ported.stderr.startsWith(UNPORTED);
    const expected = unported ? ported : await answer(args, rust);
    copy.row(`version/refuses-or-answers ${args.join(" ")}`, expected, ported);
  }

  const next = "9.8.7-rc.6";
  let restore = copy.edit("Cargo.toml", `\nversion = "${version}"\n`, `\nversion = "${next}"\n`);
  copy.row(
    "version/changed-in-cargo",
    printed(next),
    await answer(["--version"], await copy.build(RELEASE)),
  );
  restore();
  restore = copy.edit("Cargo.toml", `\nversion = "${version}"\n`, '\nversion = "next\\"\\n"\n');
  copy.row(
    "version/invalid-in-cargo",
    REFUSED,
    refusal(await copy.blood(["check"]), "has no version"),
  );
  restore();
}

async function checkHooks(copy) {
  const source = fs.readFileSync(path.join(checkout, "crates/mara/src/hooks.rs"), "utf8");
  const names = [...new Set(source.match(/"MARA_TEST_\w+"/g))].map((name) => name.slice(1, -1));
  if (!names.length) throw new Error("hooks.rs names no variable");
  copy.row("hooks/debug", names.toSorted(), hooksIn(await copy.build(DEBUG)));
  copy.row("hooks/release", [], hooksIn(await copy.build(RELEASE)));

  // With code that acts on a hook in both programs, the test build alone obeys the variable.
  const probe = copy.fresh();
  copy.add(
    `blood/mara/${probe}.blood`,
    `namespace mara

pub fn ${probe}() needs { Hooks, std.sys.Stdio } {
    if Hooks.value(.Derived) is .Some(_) { std.sys.Stdio.eprintln("hook") }
}
`,
  );
  copy.edit("blood/mara/main.blood", "run_program()", `${probe}(); run_program()`);
  copy.edit("blood/mara/debug.blood", "mara.run_program()", `mara.${probe}(); mara.run_program()`);
  const env = { MARA_TEST_DERIVED: "/derived" };
  const obeys = async (file) => (await run(file, ["--version"], { env })).stderr;
  copy.row("hooks/debug-obeys", "hook\n", await obeys(await copy.build(DEBUG)));
  const release = await copy.build(RELEASE);
  const ignored = { stderr: await obeys(release), held: hooksIn(release) };
  copy.row("hooks/release-ignores", { stderr: "", held: [] }, ignored);
  // The control: the same check finds the names in a release build of the program with the hooks.
  const leaking = await copy.build(["build", "mara.debug.main", ...RELEASE.slice(2)]);
  copy.row(
    "hooks/leaking-release-is-found",
    { stderr: "hook\n", found: true },
    { stderr: await obeys(leaking), found: hooksIn(leaking).length > 0 },
  );
}

/** The pairs of path and text that the Rust `mara project init` writes, in its order. */
async function initialized(rust, directory, template) {
  fs.mkdirSync(directory);
  const args = ["--format", "json", "project", "init", "--template", template];
  const { status, stdout, stderr } = await rust(args, directory);
  if (status !== 0) throw new Error(`mara project init --template ${template}: ${stderr}`);
  const { created } = JSON.parse(stdout);
  return created.map((name) => [name, fs.readFileSync(path.join(directory, name), "utf8")]);
}

/** The instructions of the Rust MCP server started in `cwd` with `args`. */
async function instructions(rust, args, cwd) {
  const params = {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "verify", version: "1" },
  };
  const request = JSON.stringify({ jsonrpc: "2.0", id: 1, method: "initialize", params });
  const { stdout } = await rust([...args, "mcp"], cwd, `${request}\n`);
  return JSON.parse(stdout.split("\n")[0]).result.instructions;
}

/** The texts that the port embeds, printed by a program of the workspace, against the Rust ones. */
async function checkResources(copy) {
  const surfaces = ["Cli", "McpBound", "McpUnbound"];
  const guides = ["Project", "Nothing"].flatMap((found) =>
    surfaces.map((surface) => ({ key: `${found} ${surface}`, args: `.${found}, .${surface}` })),
  );
  const probe = copy.fresh();
  // The guide is private to its namespace, and a second `main` needs one of its own.
  copy.add(
    `blood/mara/${probe}.blood`,
    `namespace mara

@derive(std.Json)
pub struct ProbeText { pub group: str, pub key: str, pub text: str }

pub fn ${probe}() -> Vec<ProbeText> {
    let all = [
        ProbeText { group: "shared", key: "catalog", text: mara.resources.CATALOG.clone() },
        ProbeText { group: "shared", key: "reporters", text: mara.resources.REPORTERS.clone() },
${guides.map(({ key, args }) => `        ProbeText { group: "guide", key: "${key}", text: render_guide(${args}) },`).join("\n")}
    ]
    for file in mara.resources.TEMPLATES {
        all.push(ProbeText { group: file.template.clone(), key: file.path.clone(), text: file.text.clone() })
    }
    for file in mara.resources.QUERIES {
        all.push(ProbeText { group: "queries", key: file.path.clone(), text: file.text.clone() })
    }
    all
}
`,
  );
  copy.add(
    `blood/mara/${probe}_main.blood`,
    `namespace mara.${probe}_main

pub fn main() -> u8 needs { std.sys.Stdio } {
    let written = try std.sys.Stdio.write_out(std.json.encode(mara.${probe}()))
    if written.is_ok() { 0 } else { 1 }
}
`,
  );
  const build = ["build", `mara.${probe}_main.main`, "--dev", "-o", "../resources-mara"];
  /** The pairs of key and text of each group, in the order of the program. */
  const embedded = async () => {
    const { status, stdout } = await run(await copy.build(build), [], { cwd: copy.scratch });
    if (status !== 0) throw new Error("the program that prints the resources failed");
    const groups = {};
    for (const { group, key, text } of JSON.parse(stdout)) (groups[group] ??= []).push([key, text]);
    return groups;
  };
  const textOf = (groups, group, key) => Object.fromEntries(groups[group])[key];
  const source = (file) => fs.readFileSync(copy.file(file), "utf8");
  /** Whether both are the same bytes; two long texts would hide the difference in the report. */
  const same = (id, expected, actual) =>
    copy.row(
      id,
      true,
      expected !== undefined && JSON.stringify(expected) === JSON.stringify(actual),
    );

  const cold = await embedded();
  const generated = source(RESOURCES);
  const catalog = "crates/mara/src/cli/code/catalog.toml";
  same("resources/catalog", source(catalog), textOf(cold, "shared", "catalog"));
  same(
    "resources/reporters",
    source("crates/mara/src/cli/results/reporters.toml"),
    textOf(cold, "shared", "reporters"),
  );
  const queries = inputsOf(copy.root).filter((file) => file.startsWith("queries/"));
  same(
    "resources/queries",
    queries.sort().map((file) => [file, source(file)]),
    cold.queries,
  );

  // The Rust program of this checkout, in projects of its own.
  const home = path.join(copy.scratch, "projects");
  fs.mkdirSync(home);
  const env = { HOME: home, TMPDIR: home, MARA_NO_DAEMON: "1" };
  const rust = (args, cwd, input) =>
    run(path.join(checkout, "target/debug/mara"), args, { cwd, env }, input);
  for (const name of ["lean", "engineering", "empty"])
    same(
      `resources/template-${name}`,
      await initialized(rust, path.join(home, name), name),
      cold[name],
    );
  const [project, nothing] = [path.join(home, "lean"), path.join(home, "none")];
  fs.mkdirSync(nothing);
  for (const [found, cwd] of Object.entries({ Project: project, Nothing: nothing })) {
    const shown = {
      Cli: (await rust(["prime"], cwd)).stdout,
      McpBound: await instructions(rust, ["--project", cwd], home),
      McpUnbound: await instructions(rust, [], cwd),
    };
    for (const [surface, text] of Object.entries(shown))
      same(
        `resources/guide-${found}-${surface}`,
        text,
        textOf(cold, "guide", `${found} ${surface}`),
      );
  }

  // The same sources give the same file, whatever was there: nothing, or a damaged one.
  const states = [];
  for (const damage of [
    () => fs.rmSync(copy.file(RESOURCES)),
    () => fs.writeFileSync(copy.file(RESOURCES), generated.replace("# Mara workflow", "# Stale")),
  ]) {
    damage();
    const { status } = await copy.blood(["check"]);
    states.push({ status, same: source(RESOURCES) === generated });
  }
  copy.row("resources/regenerated", Array(2).fill({ status: 0, same: true }), states);
  // An unchanged file keeps its time, so that Blood keeps its verdicts.
  const time = () => fs.statSync(copy.file(RESOURCES)).mtimeMs;
  const before = time();
  await copy.blood(["check"]);
  copy.row("resources/unchanged-file", before, time());

  // One changed source, with every kind of character that a literal must escape, reaches the program.
  const odd = '\n# \\ \\n "$x" ${y} $$ \t \r\n \u0001 \u007f \u00e9 \ufeff \u2028 \u{1f600}';
  const template = "crates/mara/templates/lean/rules/results.dl";
  for (const [id, file, at] of [
    ["catalog", catalog, ["shared", "catalog"]],
    ["template", template, ["lean", ".mara/rules/results.dl"]],
    ["query", "queries/go/tests.scm", ["queries", "queries/go/tests.scm"]],
  ]) {
    const kept = source(file);
    fs.writeFileSync(copy.file(file), kept + odd);
    const text = textOf(await embedded(), ...at);
    // The control: the text before the change is another one.
    copy.row(
      `resources/changed-${id}`,
      { same: true, stale: false },
      { same: text === kept + odd, stale: text === kept },
    );
    fs.writeFileSync(copy.file(file), kept);
  }

  // A source that the generator cannot read in full stops Blood, and the last file stays.
  const refuses = async (id, damage, message) => {
    const restore = damage();
    const answer = refusal(await copy.blood(["check"]), message);
    copy.row(
      `resources/${id}`,
      { ...REFUSED, kept: true },
      { ...answer, kept: source(RESOURCES) === generated },
    );
    restore();
  };
  await copy.blood(["check"]);
  await refuses(
    "missing-source",
    () => {
      const [file, aside] = [copy.file(catalog), copy.file("aside")];
      fs.renameSync(file, aside);
      return () => fs.renameSync(aside, file);
    },
    `cannot read ${catalog}`,
  );
  await refuses(
    "not-utf8",
    () => {
      const kept = source(catalog);
      fs.writeFileSync(copy.file(catalog), Buffer.concat([Buffer.from(kept), Buffer.of(255)]));
      return () => fs.writeFileSync(copy.file(catalog), kept);
    },
    `cannot read ${catalog}`,
  );
  await refuses(
    "template-not-embedded",
    () => {
      const extra = "crates/mara/templates/lean/rules/extra.dl";
      copy.add(extra, "");
      return () => fs.rmSync(copy.file(extra));
    },
    "does not embed each file",
  );
  await refuses(
    "unknown-rust-form",
    () =>
      copy.edit(
        "crates/mara/src/cli/init.rs",
        '"empty" => Some(EMPTY),',
        '"empty" => EMPTY_FILES,',
      ),
    "cannot read",
  );
}

async function checkPackages(copy) {
  // A member of its own, so that the packages of the port do not matter. Its lock starts empty.
  const lock = copy.file("blood/package.lock");
  fs.rmSync(lock, { force: true });
  const member = copy.fresh();
  copy.edit("blood/workspace.blood", "members: [", `members: ["${member}", `);
  fs.mkdirSync(copy.file(`blood/${member}`));
  copy.add(
    `blood/${member}/package.blood`,
    `Package { name: "${member}", caps: [], deps: [Dep { name: "graph", source: .Blood, caps: [] }] }\n`,
  );
  copy.add(`blood/${member}/probe.blood`, `namespace ${member}\n\npub fn probe() -> u64 { 1 }\n`);
  copy.row("packages/unlocked", REFUSED, refusal(await copy.blood(["check"]), "package.lock"));
  const locked = await copy.blood(["pkg", "lock"]);
  const fetched = await copy.blood(["pkg", "fetch"]);
  if (locked.status !== 0 || fetched.status !== 0)
    throw new Error(`cannot lock a package: ${locked.stderr}${fetched.stderr}`);
  const text = fs.readFileSync(lock, "utf8");
  // Every package of Blood's own repository comes from the release of the compiler.
  const entries = text.match(/ {4}LockedDep \{[^}]*\}/g) ?? [];
  const official = entries.filter((entry) =>
    entry.includes('"https://github.com/anomalyco/blood.git"'),
  );
  const commits = new Set(official.map((entry) => entry.match(/commit: "(\w+)"/)?.[1]));
  copy.row("packages/of-the-compiler", [UPSTREAM], [...commits]);
  const graph = entries.find((entry) => entry.includes('name: "graph"'));
  if (!graph) throw new Error("package.lock does not hold graph");
  copy.row("packages/locked", 0, (await copy.blood(["check"])).status);
  for (const [id, from, to] of [
    ["changed-hash", /hash: "blake3:./, 'hash: "blake3:_'],
    ["other-commit", `commit: "${UPSTREAM}"`, `commit: "${"0".repeat(40)}"`],
    ["other-release", `refs/tags/v${PIN}`, "refs/tags/v0.0.24"],
  ]) {
    const changed = graph.replace(from, to);
    if (changed === graph) throw new Error(`package.lock holds no ${from}`);
    fs.writeFileSync(lock, text.replace(graph, changed));
    copy.row(`packages/${id}`, REFUSED, refusal(await copy.blood(["check"]), "package.lock"));
  }
}

async function main() {
  let temporary = process.env.TMPDIR;
  if (!temporary) {
    temporary = path.join(os.homedir(), ".tmp");
    fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  }
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-blood-")));
  let rows;
  try {
    // Side by side, each on a copy and a cache of its own.
    const groups = [
      checkCompiler,
      checkInputs,
      checkStore,
      checkTurns,
      checkVersion,
      checkHooks,
      checkResources,
      checkPackages,
    ];
    // All of them end before the copies go.
    const finished = await Promise.allSettled(
      groups.map(async (check) => {
        const copy = new Copy(path.join(scratch, check.name), "first");
        await check(copy);
        return copy.rows;
      }),
    );
    const broken = finished.find(({ status }) => status === "rejected");
    if (broken) throw broken.reason;
    rows = finished.flatMap(({ value }) => value);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  const text = `[\n${rows.map((entry) => JSON.stringify(entry)).join(",\n")}\n]`;
  fs.mkdirSync(path.dirname(ROWS), { recursive: true });
  fs.writeFileSync(ROWS, `${text}\n`);
  console.log(text);
  const failed = rows.filter(
    ({ expected, actual }) => JSON.stringify(expected) !== JSON.stringify(actual),
  ).length;
  console.error(`${rows.length - failed} of ${rows.length} checks pass; rows in ${ROWS}`);
  if (failed) process.exitCode = 1;
}

main().catch((error) => {
  console.error(`blood: ${error.message}`);
  process.exitCode = 2;
});
