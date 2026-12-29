// Checks the Blood workspace in blood/ and the script that runs it (docs/distribution.mara.md,
// ADR-PORT-BASELINE, ADR-PORT-HOOKS and ADR-PORT-CALLS), on disposable copies with stores of their own.
//
//   dev verify blood
//
// Check the source checkout, pin, packages and version on a cold and a warm store and during
// concurrent builds. Check that release builds omit test hooks. Compare embedded texts with
// Rust in blood-resources.mjs. Check in blood-program.mjs that a trap ends one request alone and
// that an unfinished build leaves the last program. Include controls that must fail. Print one JSON array of rows
// {id, expected, actual} and exit as `dev verify cli` does. Each run downloads the packages of
// the port, and the first one more.
//
// Needs Blood, Clang, Node.js, `cc`, Soufflé and the Rust build. Takes 45 s for 141 checks. Writes the
// rows to target/verify/blood.json.
//
// @mara verifies ADR-PORT-BASELINE
// @mara verifies ADR-PORT-HOOKS
// @mara verifies ADR-PORT-CALLS
// @mara verifies ADR-GUIDE-IN-BINARY
// @mara verifies REQ-AGENT-GUIDE

import { spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {
  Copy,
  DEBUG,
  REFUSED,
  refusal,
  RELEASE,
  RESOURCES,
  run,
  usageOfPort,
} from "./blood-copy.mjs";
import { checkCalls, checkOptions, checkProgram } from "./blood-program.mjs";
import { checkResources } from "./blood-resources.mjs";
import { copyWorkspace, SANDBOX_SUITE } from "./blood-workspace.mjs";
import { checkout } from "./support.mjs";

/** The compiler that ADR-PORT-BASELINE names, and the commit of its release. */
const PIN = "0.0.25";
const UPSTREAM = "427981f4d5a53da52eaa1f70b75170bd23c2de46";
const ROWS = path.join(checkout, "target/verify/blood.json");

/** The tests of the engine's version line. */
const VERSION_TESTS = ["engine/version_tests.blood"];
const VERSION_TEST = "engine.the version line is one line with the name and the release";

/** The tests that start Soufflé, and the one that builds the helper of the Rust suite to pass. */
const SANDBOX_TESTS = ["mara/sandbox/confinement_tests.blood"];
const SANDBOX_CONTROL = "mara.sandbox.the helper without an attempt passes";

/**
 * The files whose tests use the host. Blood runs them each time, as it does those that count steps
 * with `std.perf`. The tests of every other file must stay pure, so that Blood caches their verdicts.
 */
const HOST_TESTS = [...SANDBOX_TESTS];

const pick = (object, ...keys) => Object.fromEntries(keys.map((key) => [key, object[key]]));
const counts = (report) => pick(report, "status", "executed", "cached", "failed", "refused");
/** What became of the test `test`. */
function testNamed({ choices, status }, test) {
  const found = choices.find(({ name }) => name === test);
  if (!found) throw new Error(`no test has the name ${test}`);
  return { status, cached: found.cached, stop: found.observation?.stop };
}
/** What became of the test that a change to the version line must break. */
const versionTest = (report) => testNamed(report, VERSION_TEST);
const COLD = ["status", "failed", "refused", "skipped", "executed", "cached"];
const UNPORTED = "mara: error[unavailable-operation]: this build in Blood does not run `";
const BROKEN = { status: 1, cached: false, stop: "Failed" };

/** The test files of `copy` that must stay pure without the files `host`, and how many tests they declare. */
function pureTests(copy, host) {
  const root = copy.file("blood");
  const files = fs
    .readdirSync(root, { recursive: true })
    .filter((file) => file.endsWith("_tests.blood"))
    .sort();
  const missing = host.filter((file) => !files.includes(file));
  if (missing.length) throw new Error(`no test file is named ${missing}`);
  const text = (file) => fs.readFileSync(path.join(root, file), "utf8");
  // In code only: a comment that names it must not exempt the file.
  const countsSteps = (file) => /\bstd\.perf\./.test(text(file).replace(/\/\/.*/g, ""));
  const pure = files.filter((file) => !host.includes(file) && !countsSteps(file));
  const declared = pure.flatMap((file) => text(file).match(/^test "/gm) ?? []);
  return { files: pure, count: declared.length };
}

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
  allPure: true,
  uncachedPure: [],
});

/** Whether most verdicts of a warm run come from the store. */
const mostCached = ({ cached, picked }) => cached * 2 > picked;

/**
 * Runs the unchanged workspace again after the run `before`. Gives what `warmed` expects of it, and
 * its report. The tests of the files `host` run each time.
 */
async function warmRun(copy, before, host = HOST_TESTS) {
  const warm = await copy.test();
  // Blood reports no file for a test, so a run of the pure files alone names theirs.
  const { files, count } = pureTests(copy, host);
  const pure = names(await copy.test(files));
  const kept = new Set(names({ choices: warm.choices.filter(({ cached }) => cached) }));
  const kinds = {
    ...pick(warm, "status", "failed", "refused", "skipped", "omitted", "passed"),
    sameTests: JSON.stringify(names(warm)) === JSON.stringify(names(before)),
    allPure: pure.length === count,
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
  const file = `mara/${title}_tests.blood`;
  const probe = `blood/${file}`;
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
  const beside = await warmRun(copy, grown, [...HOST_TESTS, file]);
  copy.row(
    "store/host-test-added",
    { ...warmed(grown), ran: [...ran(own.warm), hostTest].sort() },
    { ...beside.kinds, ran: ran(beside.warm) },
  );
  const added = (await copy.test([file])).choices;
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

  // The tests of the sandbox build the helper of their own copy.
  const main = "int main(int argc, char **argv) {";
  copy.edit(SANDBOX_SUITE, main, `${main} return 3;`);
  source.row(
    "inputs/changed-helper",
    BROKEN,
    testNamed(await copy.test(SANDBOX_TESTS), SANDBOX_CONTROL),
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
    // The usage of the port lacks the one operation that stays in Rust.
    if (!args.length) expected.stdout = usageOfPort(expected.stdout);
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
  for (const entry of ["release", "debug"])
    copy.edit(
      `blood/mara/${entry}.blood`,
      "mara.run_program(",
      `mara.${probe}(); mara.run_program(`,
    );
  const env = { MARA_TEST_DERIVED: "/derived" };
  const obeys = async (file) => (await run(file, ["--version"], { env })).stderr;
  copy.row("hooks/debug-obeys", "hook\n", await obeys(await copy.build(DEBUG)));
  const release = await copy.build(RELEASE);
  const ignored = { stderr: await obeys(release), held: hooksIn(release) };
  copy.row("hooks/release-ignores", { stderr: "", held: [] }, ignored);
  // The control: the same check finds the names in a release build of the program with the hooks.
  const leaking = await copy.build(["program", "debug", "--release", ...RELEASE.slice(2)]);
  copy.row(
    "hooks/leaking-release-is-found",
    { stderr: "hook\n", found: true },
    { stderr: await obeys(leaking), found: hooksIn(leaking).length > 0 },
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

/** A machine without the packages of the port gets them, but only those that the lock file names. */
async function checkFetch(copy) {
  const lock = copy.file("blood/package.lock");
  const text = fs.readFileSync(lock, "utf8");
  // Git reaches no server through a proxy that is not there.
  const offline = { https_proxy: "http://127.0.0.1:1" };
  const check = async (cache, env = {}) => {
    const BLOOD_PKG_CACHE = path.join(copy.scratch, cache);
    const answer = await copy.blood(["check"], { BLOOD_PKG_CACHE, ...env });
    return { ...answer, lock: fs.readFileSync(lock, "utf8") };
  };
  // The control: without it, the third row would not show that a full cache needs no network.
  copy.row("fetch/offline", REFUSED, refusal(await check("empty", offline), "cannot fetch"));
  const fresh = await check("packages");
  copy.row(
    "fetch/fresh",
    { status: 0, lockKept: true },
    { status: fresh.status, lockKept: fresh.lock === text },
  );
  copy.row("fetch/cached-offline", 0, (await check("packages", offline)).status);
  const first = text.match(/hash: "blake3:(.)/);
  if (!first) throw new Error("package.lock holds no hash");
  const wrong = text.replace(first[0], `hash: "blake3:${first[1] === "0" ? "1" : "0"}`);
  fs.writeFileSync(lock, wrong);
  const refused = await check("wrong");
  copy.row(
    "fetch/wrong-hash",
    { ...REFUSED, lockKept: true },
    { ...refusal(refused, "hash mismatch"), lockKept: refused.lock === wrong },
  );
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
      checkCalls,
      checkProgram,
      checkOptions,
      checkResources,
      checkPackages,
      checkFetch,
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
