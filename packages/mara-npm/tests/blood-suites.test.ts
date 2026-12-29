// The nextest suites of scripts/blood-evidence.mjs (ADR-PORT-REPORTS, ADR-PORT-PROOF): which cases
// count, for which source, and what a run of them needs. The disposable projects have a small Rust
// package `mara`, whose integration tests start the Blood executable with real Cargo and nextest.

import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { type TestContext, describe, test } from "vitest";
import {
  coverageProblems,
  placedRows,
  profileProblems,
  rowProblems,
  suiteProblems,
} from "../../../scripts/blood-checks.mjs";
import { nextestConfiguration } from "../../../scripts/blood-cargo.mjs";
import { ownFile } from "../../../scripts/blood-process.mjs";
import { buildSubstitute } from "../../../scripts/blood-substitutes.mjs";
import {
  CONTRACT,
  MARKED,
  Project,
  isInstalled,
  repository,
  sources,
  temporary,
  write,
} from "./blood-project.ts";
import { git } from "./support.ts";

const HEADING = "rust_suite\trust_test\trunner\tcase\n";
const BY_NEXTEST = `${CONTRACT}\tnextest\tmara::value prints_two\n`;
const TESTS = "crates/mara/tests/value.rs";

const rustTests = `use std::process::Command;

fn printed() -> String {
    let file = std::env::var("MARA_BIN").expect("MARA_BIN names the build");
    let output = Command::new(file).output().expect("start the build");
    String::from_utf8(output.stdout).expect("the build prints text")
}

// @mara verifies REQ-TWO
#[test]
fn prints_two() {
    assert_eq!(printed(), "2\\n");
}

#[test]
fn prints_a_line() {
    assert_eq!(printed().lines().count(), 1);
}

#[cfg(debug_assertions)]
#[test]
fn needs_a_debug_build() {
    assert_eq!(printed(), "2\\n");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "times a release build")]
fn needs_a_release_build() {
    assert_eq!(printed(), "2\\n");
}

#[test]
#[ignore = "runs nightly"]
fn runs_nightly_64x() {
    panic!("no evidence run starts this");
}
`;

const debugSuite = { needs: ["test"], filter: "kind(test)" };
const releaseSuite = { needs: ["release"], filter: "kind(test)" };

const configured = (suites: Record<string, unknown>) =>
  JSON.stringify({ ...JSON.parse(sources["reference/blood-evidence.json"]), suites });

const cargo: Record<string, string> = {
  // The toolchain that also builds for WebAssembly.
  "rust-toolchain.toml": fs.readFileSync(path.join(repository, "rust-toolchain.toml"), "utf8"),
  "Cargo.toml": '[workspace]\nmembers = ["crates/mara"]\nresolver = "3"\n',
  "Cargo.lock": 'version = 4\n\n[[package]]\nname = "mara"\nversion = "0.0.0"\n',
  ".config/nextest.toml": '[profile.default.junit]\npath = "junit.xml"\n',
  "crates/mara/Cargo.toml":
    '[package]\nname = "mara"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n',
  "crates/mara/src/main.rs": "fn main() {}\n",
  [TESTS]: rustTests,
  "reference/blood-checks.tsv": HEADING + BY_NEXTEST,
};

/** A project whose suites need Soufflé too, which its own scripts prepare as in this repository. */
function withSuites(
  t: TestContext,
  suites: Record<string, unknown>,
  changes: Record<string, string> = {},
) {
  const project = new Project(t, {
    ...cargo,
    "reference/blood-evidence.json": configured(suites),
    ...changes,
  });
  fs.cpSync(path.join(repository, "souffle"), path.join(project.directory, "souffle"), {
    recursive: true,
  });
  project.commit();
  return project;
}

// A compiler that builds with other settings than Cargo says.
const rustcWrapper = '#!/bin/sh\nexec rustc "$@" -C debug-assertions=yes\n';
// A setup script of nextest that selects the executable `file`.
const setup = (file: string) => `#!/bin/sh\necho "MARA_BIN=${file}" >>"$NEXTEST_ENV"\n`;

/**
 * Gives the runs of `project` a user of their own, whose files are in the directory `user`: Cargo's
 * `home`, `config` for other tools, and the caches in `above/cache`, where a run works.
 */
function surround(t: TestContext, project: Project) {
  const user = temporary(t);
  const cache = path.join(user, "above/cache");
  const real = process.env.XDG_CACHE_HOME ?? path.join(os.homedir(), ".cache");
  // What the user's tools keep there stays in reach, such as Mara's grammars and the built Soufflé.
  const shared = fs.readdirSync(real).filter((name) => name !== "mara-build");
  fs.mkdirSync(path.join(cache, "mara-build"), { recursive: true });
  for (const name of [...shared, "mara-build/souffle"]) {
    fs.symlinkSync(path.join(real, name), path.join(cache, name));
  }
  Object.assign(project.environment, {
    CARGO_HOME: path.join(user, "home"),
    XDG_CACHE_HOME: cache,
    XDG_CONFIG_HOME: path.join(user, "config"),
  });
  return user;
}

// @mara verifies ADR-PORT-REPORTS
test("a report of a suite has exactly the enabled tests", () => {
  const row = (name: string, result = "pass") => [
    "run",
    "candidate",
    name,
    1,
    result,
    "",
    0,
    "",
    "",
  ];
  const [a, b] = ["mara::one a", "mara::one b"];
  assert.deepEqual(suiteProblems("s", [a, b], [row(a), row(b)]), []);
  assert.deepEqual(suiteProblems("s", [a, b], [row(a)]), [`no result: s: ${b}`]);
  assert.deepEqual(suiteProblems("s", [a], [row(a), row(b)]), [`stale report: s: no test ${b}`]);
  assert.deepEqual(suiteProblems("s", [], []), ["the suite s has no test"]);
});

// @mara verifies ADR-PORT-PROOF
test("each build's enabled tests need a suite of that build", () => {
  const [both, debugOnly, releaseOnly, other] = ["p a", "p b", "p c", "q a"];
  const debug = { enabled: [both, debugOnly, other], places: [] };
  const release = { enabled: [both, releaseOnly, other], places: [] };
  const problems = (inDebug: string[], inRelease: string[]) =>
    coverageProblems(
      { debug, release },
      {
        debug: { release: false, enabled: inDebug },
        release: { release: true, enabled: inRelease },
      },
    );
  assert.deepEqual(problems([both, debugOnly, other], [both, releaseOnly]), []);
  // A release run stands for no debug run of the same test, nor the other way round.
  assert.deepEqual(problems([debugOnly, other], [both, releaseOnly]), [
    `no suite runs in the debug build: ${both}`,
  ]);
  assert.deepEqual(problems([both, debugOnly, other], [releaseOnly]), [
    `no suite runs in the release build: ${both}`,
  ]);
  assert.deepEqual(problems([both, debugOnly, other], []), [
    `no suite runs in the release build: ${both}`,
    `no suite runs in the release build: ${releaseOnly}`,
  ]);
});

// @mara verifies ADR-PORT-PROOF
test("a declared integration test that no build has is a problem", () => {
  type Place = [name: string, path: string, line: number];
  const row = { line: 3, suite: "", test: "a", name: "", state: "not_run", missing: "" };
  const check = (changes: Partial<typeof row> & { path: string }, places: Place[]) => {
    // Another declaration of the file starts at line 9.
    const { path } = changes;
    const other = { ...row, path, line: 9, test: "z", name: "mara::value z", state: "pass" };
    const built = [...places, ["mara::value z", path, 9] as Place].map(([name, path, line]) => ({
      name,
      path,
      line,
    }));
    const execution = placedRows(
      [{ ...row, ...changes }, other],
      [{ places: built, ran: ["mara::value a", "mara::value z"] }],
    );
    return rowProblems({ execution, unmatched: [], ranBloodTests: true, complete: true });
  };
  const problems = (path: string, ...places: Place[]) => check({ path }, places);
  const absent = (path: string) => [`no build has the test: ${path}:3 a`];
  assert.deepEqual(problems(TESTS, ["mara::value a", TESTS, 3]), []);
  assert.deepEqual(problems(TESTS, ["mara::value b", TESTS, 3]), absent(TESTS));
  // A macro made these, and nothing shows that it made them of the declaration.
  assert.deepEqual(problems(TESTS, ["mara::value a", TESTS, 5]), absent(TESTS));
  assert.deepEqual(problems(TESTS, ["mara::value a::case_1", TESTS, 3]), absent(TESTS));
  // The name of the test, in another declaration of the file or in another file.
  assert.deepEqual(problems(TESTS, ["mara::value inner::a", TESTS, 12]), absent(TESTS));
  for (const path of ["value/mod.rs", "value/unused.rs", "support/shared.rs"]) {
    const file = `crates/mara/tests/${path}`;
    const [other, inFile]: Place[] = [
      ["mara::value unused::a", TESTS, 3],
      ["mara::value anywhere::a", file, 3],
    ];
    assert.deepEqual(problems(file, other), absent(file));
    // Whatever module a `#[path]` makes of it.
    assert.deepEqual(problems(file, inFile), []);
  }
  const inner = { path: TESTS, suite: "deep::inner" };
  assert.deepEqual(check(inner, [["mara::value deep::inner::a", TESTS, 3]]), []);
  assert.deepEqual(check(inner, [["mara::value inner::a", TESTS, 3]]), absent(TESTS));
  // A case counts only for the declaration that the build made it of.
  const ran = { path: TESTS, name: "mara::value a", state: "pass" };
  assert.deepEqual(check(ran, [["mara::value a", TESTS, 3]]), []);
  assert.deepEqual(check(ran, [["mara::value a", "crates/mara/tests/b.rs", 3]]), [
    `misplaced: ${TESTS}:3 mara::value a`,
  ]);
});

// @mara verifies ADR-PORT-REPORTS
test("a case counts only where each build that ran it has the test", () => {
  const name = "mara::value a";
  const row = { path: TESTS, line: 3, suite: "", test: "a", name, state: "pass", missing: "" };
  const [here, elsewhere] = [3, 9].map((line) => [{ name, path: TESTS, line }]);
  const stateOf = (...builds: { places: typeof here; ran?: string[] }[]) =>
    placedRows([row], builds)[0].state;
  const ran = [name];
  assert.equal(stateOf({ places: here, ran }), "pass");
  assert.equal(stateOf({ places: here, ran }, { places: elsewhere }), "pass");
  // The test is there in a build that ran other cases, or in a list of every test.
  assert.equal(stateOf({ places: elsewhere, ran }, { places: here, ran: [] }), "misplaced");
  assert.equal(stateOf({ places: elsewhere, ran }, { places: here }), "misplaced");
  assert.equal(stateOf({ places: elsewhere, ran }, { places: here, ran }), "misplaced");
  assert.equal(stateOf({ places: here }), "misplaced");
});

// @mara verifies ADR-PORT-REPORTS
test("a run writes and removes only files of its own copy, and through no link", (t) => {
  const directory = temporary(t);
  const at = (name: string) => path.join(directory, name);
  write(directory, { "copy/debug/mara": "", "user/mara": "" });
  fs.symlinkSync(at("user"), at("copy/linked"));
  fs.symlinkSync("mara", at("copy/debug/link"));
  fs.symlinkSync(at("user/absent"), at("copy/debug/dangling"));
  for (const name of ["debug/mara", "debug/new", at("copy/debug/mara")]) {
    assert.equal(ownFile(at("copy"), name), path.resolve(at("copy"), name));
  }
  const refused = ["linked", "linked/mara", "debug/link", "debug/dangling", "../user/mara"];
  for (const name of [...refused, at("user/mara")]) {
    assert.throws(() => ownFile(at("copy"), name), /is a link or outside/, name);
  }
});

// @mara verifies ADR-PORT-REPORTS
test("nextest's configuration of a run has the rules of the repository's default profile", () => {
  const read = (file: string) => fs.readFileSync(path.join(repository, file), "utf8");
  const tables = (text: string) =>
    text
      .split(/^(?=\[)/m)
      .filter((table) => /^\[+profile\.default\b/.test(table))
      .map((table) => table.replace(/#.*$/gm, "").trim());
  const [report, ...rules] = tables(read(".config/nextest.toml"));
  const inRun = tables(nextestConfiguration("/store"));
  // Without the name of the binary, which nextest refuses where a source does not have it.
  const carried = rules.map((rule) => rule.replace("binary_id(=mara::hosts) & ", ""));
  assert.deepEqual(inRun, [report, ...carried]);
  assert.match(inRun[1], /'test\(=library_timing\)'/);
  assert.match(read("crates/mara/tests/hosts/main.rs"), /^fn library_timing\(/m);
});

// @mara verifies ADR-PORT-REPORTS
test("a test build has the settings of its profile", () => {
  const built = (test: boolean, debug_assertions: boolean, opt_level = "3") => ({
    reason: "compiler-artifact",
    target: { name: "value" },
    profile: { test, opt_level, debug_assertions, overflow_checks: debug_assertions },
  });
  const finished = { reason: "build-finished" };
  assert.deepEqual(profileProblems([built(true, false), finished], true), []);
  assert.deepEqual(profileProblems([built(true, true, "0"), finished], false), []);
  // A dependency has settings of its own.
  assert.deepEqual(profileProblems([built(false, true), built(true, false)], true), []);
  assert.match(profileProblems([built(true, true)], true).join(), /`debug_assertions` true/);
  assert.match(profileProblems([built(true, false, "0")], false).join(), /`overflow_checks` false/);
  assert.match(profileProblems([built(true, false, "1")], true).join(), /`opt_level` "1"/);
  assert.deepEqual(profileProblems([finished], true), ["Cargo names no test executable"]);
});

// @mara verifies ADR-PORT-REPORTS
test("a substitute addon loads with the exports of the artifact and fails each call", async (t) => {
  const directory = temporary(t);
  const [none, first, second] = ["none", "first", "second"].map((name) =>
    path.join(directory, `${name}.node`),
  );
  const callOf = (file: string) => {
    const script =
      "const at = { exports: {} }; process.dlopen(at, process.argv[1]); at.exports.call('{}')";
    return spawnSync(process.execPath, ["-e", script, file], { encoding: "utf8" });
  };
  fs.writeFileSync(none, "no addon");
  await buildSubstitute(repository, "addon", none, first);
  assert.match(callOf(first).stderr, /at\.exports\.call is not a function/);
  // A supported build with an export, and then the substitute for that.
  const source = fs.readFileSync(`${first}.rs`, "utf8");
  fs.writeFileSync(`${first}.rs`, source.replace("CStr] = &[]", 'CStr] = &[c"call"]'));
  const options = ["--edition", "2024", "--crate-name", "first", "--crate-type", "cdylib"];
  execFileSync("rustc", [...options, "-o", first, `${first}.rs`], { cwd: repository });
  await buildSubstitute(repository, "addon", first, second);
  assert.match(callOf(second).stderr, /Error: a substitute answers nothing/);
});

// @mara verifies ADR-PORT-REPORTS
test("a substitute module has the signatures of the artifact and traps on each call", async (t) => {
  const directory = temporary(t);
  const [first, second] = ["first", "second"].map((name) => path.join(directory, `${name}.wasm`));
  fs.writeFileSync(
    `${first}.rs`,
    '#[unsafe(no_mangle)]\npub extern "C" fn sum(a: u64, b: u64) -> u64 { a + b }\n' +
      '#[unsafe(no_mangle)]\npub extern "C" fn half(a: f64) -> f64 { a / 2.0 }\n' +
      '#[unsafe(no_mangle)]\npub extern "C" fn nothing() {}\n',
  );
  const options = ["--edition", "2024", "--crate-name", "first", "--crate-type", "cdylib"];
  const target = ["--target", "wasm32-unknown-unknown"];
  execFileSync("rustc", [...options, ...target, "-o", first, `${first}.rs`], { cwd: repository });
  await buildSubstitute(repository, "browser", first, second);
  // The length of each function, and whether a call of it traps.
  const script = `
    const module = new WebAssembly.Module(fs.readFileSync(process.argv[1]));
    const { exports } = new WebAssembly.Instance(module);
    const calls = { sum: [1n, 2n], half: [1], nothing: [] };
    const traps = (name) => {
      try { exports[name](...calls[name]); } catch (error) {
        return error instanceof WebAssembly.RuntimeError;
      }
      return false;
    };
    const rows = Object.keys(calls).map((name) => [name, exports[name].length, traps(name)]);
    console.log(JSON.stringify(rows));`;
  const functionsOf = (file: string) =>
    JSON.parse(execFileSync(process.execPath, ["-e", script, file], { encoding: "utf8" }));
  const expected = (traps: boolean) => [
    ["sum", 2, traps],
    ["half", 1, traps],
    ["nothing", 0, traps],
  ];
  assert.deepEqual(functionsOf(first), expected(false));
  assert.deepEqual(functionsOf(second), expected(true));
});

describe.skipIf(!isInstalled)("blood-evidence suites", { concurrent: true }, () => {
  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a planted nextest report changes nothing in a run", async (t) => {
    const project = withSuites(t, { functional: debugSuite });
    const passed = await project.evidence("suite:functional");
    assert.equal(passed.status, 0, passed.output);
    assert.match(passed.stdout, /Cases: 3 of 3 passed/);
    assert.match(passed.stdout, /Contracts of Rust alone: 1 proven, 0 not/);

    // Only the Rust assertion changes, so Blood builds the same executable. The passing report is
    // where nextest writes its own, and beside the evidence.
    const report = fs.readFileSync(project.file("functional.xml"), "utf8");
    write(project.directory, {
      "target/nextest/default/junit.xml": report,
      "target/blood-evidence/functional.xml": report,
    });
    project.commit({ [TESTS]: rustTests.replace('"2\\n"', '"3\\n"') });
    const failed = await project.evidence("suite:functional");
    assert.equal(failed.status, 1);
    assert.match(failed.stderr, /fail: .*value\.rs:\d+ mara::value prints_two/);
    assert.match(failed.stdout, /Contracts of Rust alone: 0 proven, 1 not/);

    project.commit({ [TESTS]: rustTests });
    const repaired = await project.evidence("suite:functional");
    assert.equal(repaired.status, 0, repaired.output);
    assert.match(repaired.stdout, /Contracts of Rust alone: 1 proven, 0 not/);

    const filtered = await project.evidence("suite:functional", "--filter", "test(prints)");
    assert.equal(filtered.status, 0, filtered.output);
    assert.match(filtered.stdout, /Cases: 2 of 2 passed/);
    const planted = path.join(project.directory, "target/blood-evidence/functional.xml");
    assert.equal(fs.readFileSync(planted, "utf8"), report);
  });

  // @mara verifies ADR-PORT-PROOF
  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a full proof runs every enabled test of both builds", async (t) => {
    const narrow = { ...debugSuite, filter: "kind(test) & not test(prints_a_line)" };
    const project = withSuites(t, { functional: narrow });
    const packed = await project.evidence("release", "addon", "browser");
    assert.equal(packed.status, 0, packed.output);
    const tarball = project.pack();
    const omitted = await project.evidence("--package", tarball);
    assert.equal(omitted.status, 1);
    assert.match(omitted.stderr, /no suite runs in the debug build: mara::value prints_a_line/);
    assert.match(omitted.stderr, /no suite runs in the release build: mara::value needs_a_release/);
    assert.doesNotMatch(omitted.stderr, /runs_nightly_64x|unproven/);
    assert.match(omitted.stdout, /FAILED full proof/);
    assert.doesNotMatch(omitted.stdout, /Parts: all of the full proof/);
    assert.equal(project.json("run.json").requested, "full");
    assert.equal(project.json("result.json").complete, false);
    // Its rows claim no more than its summary: a case that they lack is not known to be absent.
    const stateOf = (name: string) =>
      project.json("test-execution.json").find((row: unknown[]) => row[3] === name)[7];
    assert.equal(stateOf("prints_a_line"), "unavailable");
    assert.equal(stateOf("prints_two"), "pass");

    const suites = { functional: debugSuite, performance: releaseSuite };
    project.commit({ "reference/blood-evidence.json": configured(suites) });
    const passed = await project.evidence("--package", tarball);
    assert.equal(passed.status, 0, passed.output);
    assert.match(passed.stdout, /Parts: all of the full proof/);
    assert.equal(project.json("result.json").complete, true);
    assert.equal(stateOf("prints_a_line"), "pass");
    assert.equal(stateOf("runs_nightly_64x"), "not_run");

    const absent = await project.evidence("--package", `${tarball}.absent`);
    assert.equal(absent.status, 1);
    assert.match(absent.stderr, /no file .*\.absent/);
    assert.doesNotMatch(absent.stdout, /full proof|proven/);
    const filtered = await project.evidence("--package", tarball, "--filter", "all()");
    assert.equal(filtered.status, 1);
    assert.match(filtered.stderr, /--filter gives only partial evidence/);
  });

  // @mara verifies ADR-PORT-PROOF
  test("a full proof needs each integration test in a build, and those of contracts in a run", async (t) => {
    const project = withSuites(t, { functional: debugSuite, performance: releaseSuite });
    const packed = await project.evidence("release", "addon", "browser");
    assert.equal(packed.status, 0, packed.output);
    const tarball = project.pack();
    // Cargo compiles none of these files, and each has the name of a test that ran. A test can also
    // embed one, and then Cargo names it as an input.
    const test = "#[test]\nfn needs_a_debug_build() { panic!() }\n";
    const other = "mod other {\n    #[test]\n    fn present() {}\n}\n";
    const orphanFiles = {
      "crates/mara/tests/orphan/checks.rs": test,
      "crates/mara/tests/value/mod.rs": test,
      "crates/mara/tests/value/unused.rs": other,
      "crates/mara/tests/value/embedded.rs": test,
    };
    const orphans = Object.keys(orphanFiles);
    const compiled =
      `mod unused {\n${other}}\n#[path = "support/shared.rs"]\nmod shared;\n` +
      'const _: &str = include_str!("value/embedded.rs");\n' +
      "// @mara verifies REQ-TWO\n#[test]\n#[ignore]\nfn starts_never() {}\n";
    project.commit({
      ...orphanFiles,
      [TESTS]: rustTests + compiled,
      "crates/mara/tests/support/shared.rs": "#[test]\nfn is_included() {}\n",
    });
    const uncompiled = await project.evidence("--package", tarball);
    assert.equal(uncompiled.status, 1, uncompiled.output);
    for (const file of orphans) {
      assert.ok(uncompiled.stderr.includes(`no build has the test: ${file}:`), uncompiled.stderr);
    }
    const named = uncompiled.stderr.match(/no build has the test: .*/g);
    assert.equal(named?.length, orphans.length, uncompiled.stderr);
    // The proof of a contract also needs each of its tests to run.
    assert.match(uncompiled.stderr, /no run has the test of REQ-TWO: .*value\.rs:\d+ starts_never/);
    assert.equal(project.json("result.json").complete, false);
  });

  // @mara verifies ADR-PORT-PROOF
  // @mara verifies ADR-PORT-REPORTS
  test("a test without an answer of the artifact proves nothing", async (t) => {
    const tests = `
fn checked() -> std::path::PathBuf {
    let file = std::path::PathBuf::from(std::env::var("MARA_BIN").unwrap());
    assert!(file.is_file());
    file
}

// @mara verifies REQ-TWO
#[test]
fn starts_the_rust_build() {
    checked();
    let status = Command::new(env!("CARGO_BIN_EXE_mara")).status().unwrap();
    assert!(status.success());
}

// @mara verifies REQ-TWO
#[test]
fn starts_the_build() {
    Command::new(checked()).output().unwrap();
}

// @mara verifies REQ-TWO
#[test]
#[ignore = "runs nightly"]
fn prints_nightly() {
    assert_eq!(printed(), "2\\n");
}
`;
    const names = ["starts_the_rust_build", "starts_the_build", "prints_two"];
    const nightly = { ...debugSuite, ignored: "only", filter: "test(=prints_nightly)" };
    const project = withSuites(
      t,
      { functional: debugSuite, nightly, performance: releaseSuite },
      {
        [TESTS]: rustTests + tests,
        "reference/blood-checks.tsv":
          HEADING + names.map((name) => `${CONTRACT}\tnextest\tmara::value ${name}\n`).join(""),
      },
    );
    const borrowed = await project.evidence("suite:functional");
    assert.equal(borrowed.status, 1, borrowed.output);
    assert.match(borrowed.stderr, /fail: .*value\.rs:\d+ mara::value starts_the_rust_build/);
    assert.match(borrowed.stdout, /Contracts of Rust alone: 0 proven, 1 not/);
    assert.deepEqual(project.json("contracts.json")[0].why, [
      "mara::value starts_the_rust_build is fail",
      "mara::value starts_the_build passes on a substitute that answers nothing",
    ]);

    // A suite can run the tests that others ignore.
    const table = `${HEADING}${CONTRACT}\tnextest\tmara::value prints_nightly\n`;
    project.commit({ "reference/blood-checks.tsv": table });
    const ignored = await project.evidence("suite:nightly");
    assert.equal(ignored.status, 0, ignored.output);
    assert.match(ignored.stdout, /Cases: 1 of 1 passed/);
    assert.match(ignored.stdout, /Contracts of Rust alone: 1 proven, 0 not/);

    // With debug assertions, the release build ignores the test that is for it alone.
    const profile = "\n[profile.release]\ndebug-assertions = true\n";
    project.commit({ "Cargo.toml": cargo["Cargo.toml"] + profile });
    const debugged = await project.evidence("suite:performance");
    assert.equal(debugged.status, 1, debugged.output);
    assert.match(debugged.stderr, /Cargo builds value for release with `debug_assertions` true/);
    assert.doesNotMatch(debugged.stdout, /proven/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a disabled declaration takes no result of a test that a macro makes", async (t) => {
    const enabled = `#[test]\nfn prints_two() {\n    assert_eq!(printed(), "2\\n");\n}\n`;
    const macro =
      "macro_rules! check { ($name:ident) => {\n" +
      '    #[test] fn $name() { assert_eq!(printed(), "2\\n"); }\n} }\n';
    assert.ok(rustTests.includes(enabled));
    const disabled = "#[cfg(any())]\n#[test]\nfn prints_two() { panic!() }";
    const project = withSuites(t, { functional: debugSuite });
    // Below the declaration, and on its line.
    for (const between of ["\n\n", " "]) {
      const replaced = rustTests.replace(enabled, `${disabled}${between}check!(prints_two);\n`);
      project.commit({ [TESTS]: macro + replaced });
      const borrowed = await project.evidence("suite:functional");
      assert.equal(borrowed.status, 1, borrowed.output);
      assert.match(borrowed.stderr, /misplaced: .*value\.rs:\d+ mara::value prints_two/);
      assert.match(borrowed.stdout, /Contracts of Rust alone: 0 proven, 1 not/);
    }
  });

  // @mara verifies ADR-PORT-PROOF
  // @mara verifies ADR-PORT-REPORTS
  test("a declaration of one build takes no result of another build", async (t) => {
    const marked = "// @mara verifies REQ-TWO\n#[test]\nfn prints_two() {";
    assert.ok(rustTests.includes(marked));
    // The debug build ignores the declaration, and the release build has only the test of the macro.
    const debugOnly = marked.replace(
      "#[test]",
      '#[cfg(debug_assertions)]\n#[test]\n#[ignore = "never runs"]',
    );
    const macro =
      "macro_rules! check { ($name:ident) => {\n" +
      '    #[test] fn $name() { assert_eq!(printed(), "2\\n"); }\n} }\n' +
      "#[cfg(not(debug_assertions))]\ncheck!(prints_two);\n";
    const suites = { functional: debugSuite, performance: releaseSuite };
    const project = withSuites(t, suites, {
      [TESTS]: rustTests.replace(marked, debugOnly) + macro,
    });
    const isRefused = ({
      status,
      stdout,
      stderr,
      output,
    }: Awaited<ReturnType<Project["evidence"]>>) => {
      assert.equal(status, 1, output);
      assert.match(stderr, /misplaced: .*value\.rs:\d+ mara::value prints_two/);
      assert.match(stdout, /Contracts of Rust alone: 0 proven, 1 not/);
      assert.equal(project.json("result.json").complete, false);
    };
    isRefused(await project.evidence("suite:functional", "suite:performance"));
    const packed = await project.evidence("release", "addon", "browser");
    assert.equal(packed.status, 0, packed.output);
    // Also beside the lists of every test, one of which has the declaration.
    isRefused(await project.evidence("--package", project.pack()));
  });

  // @mara verifies ADR-PORT-REPORTS
  test("no setting of the user or the source changes what a run proves", async (t) => {
    const project = withSuites(t, { functional: debugSuite, performance: releaseSuite });
    const user = surround(t, project);
    const older = path.join(user, "older");
    write(user, { older: "#!/bin/sh\necho 2\n", rustc: rustcWrapper, tests: setup(older) });
    for (const name of ["older", "rustc", "tests"]) {
      fs.chmodSync(path.join(user, name), 0o755);
    }
    // The first suite has two tests that fail on this candidate, and the older one passes them.
    const broken = sources["blood/app/debug.blood"].replace("${engine.value()}", "3");
    project.commit({ "blood/app/debug.blood": broken });
    const nextest = path.join(project.directory, ".config/nextest.toml");
    const report = cargo[".config/nextest.toml"];
    const profile = report.replace("[profile.default.junit]", "[profile.default]\n%\n$&");
    const scripts = (kind: string, command: string) =>
      `experimental = ["${kind}-scripts"]\n${report}[scripts.${kind}.x]\ncommand = '${command}'\n` +
      `[[profile.default.scripts]]\nfilter = "all()"\n`;
    const [home, above] = ["home/config.toml", "above/.cargo/config.toml"].map((name) =>
      path.join(user, name),
    );
    const settings = [
      ["env", home, `[env]\nMARA_BIN = { value = '${older}', force = true }\n`],
      ["runner", above, `[target.'cfg(all())']\nrunner = ["env", "MARA_BIN=${older}"]\n`],
      ["arguments", nextest, profile.replace("%", 'run-extra-args = ["--list"]')],
      ["filter", nextest, profile.replace("%", "default-filter = 'test(prints_a_line)'")],
      ["wrapper", nextest, `${scripts("wrapper", "true")}run-wrapper = "x"\n`],
      ["setup", nextest, `${scripts("setup", path.join(user, "tests"))}setup = "x"\n`],
    ];
    for (const [name, file, text] of settings) {
      write(path.dirname(file), { [path.basename(file)]: text });
      const result = await project.evidence("suite:functional");
      assert.equal(result.status, 1, `${name}: ${result.output}`);
      assert.match(result.stdout, /Cases: 1 of 3 passed/, name);
      assert.match(result.stderr, /fail: .*value\.rs:\d+ mara::value prints_two/, name);
      if (file === nextest) write(project.directory, { ".config/nextest.toml": report });
      else fs.rmSync(file);
    }

    // What Cargo's messages do not show: another compiler, from an included file, and a linker.
    write(user, {
      "home/config.toml": "include = ['more.toml']\n",
      "home/more.toml":
        `[build]\nrustc = '${path.join(user, "rustc")}'\n` +
        "[target.'cfg(all())']\nlinker = '/nonexistent/linker'\n",
    });
    const compiled = await project.evidence("suite:performance");
    assert.equal(compiled.status, 0, compiled.output);
    const xml = fs.readFileSync(project.file("performance.xml"), "utf8");
    assert.match(xml, /needs_a_release_build/);
    assert.doesNotMatch(xml, /needs_a_debug_build/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a run opens no configuration of Cargo or nextest but its own", async (t) => {
    const project = withSuites(t, { functional: debugSuite, performance: releaseSuite });
    const user = surround(t, project);
    // Whichever of these files Cargo or nextest opened would end the run.
    const invalid = "no TOML\n";
    write(user, {
      "home/config": invalid,
      "home/config.toml": invalid,
      "home/credentials.toml": invalid,
      "above/.cargo/config.toml": invalid,
      "above/.config/nextest.toml": invalid,
      "config/nextest/config.toml": invalid,
    });
    project.commit({ ".config/nextest.toml": invalid });
    const result = await project.evidence("suite:functional", "suite:performance");
    assert.equal(result.status, 0, result.output);
    assert.match(result.stdout, /Cases: 4 of 4 passed/);

    // In the source it can matter to other builds, and a run would not show that.
    project.commit({ "crates/mara/.cargo/config.toml": "" });
    const refused = await project.evidence("suite:functional");
    assert.equal(refused.status, 1, refused.output);
    assert.match(refused.stderr, /a run does not read crates\/mara\/\.cargo\/config\.toml/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a run builds and removes nothing in the target directory of its user", async (t) => {
    const project = withSuites(t, { functional: debugSuite });
    const shared = temporary(t);
    const kept = path.join(shared, "debug/mara");
    write(shared, { "debug/mara": "the build of the user\n" });
    const directories = `[build]\ntarget-dir = '${shared}'\nbuild-dir = '${shared}'\n`;
    const isUnchanged = () => {
      assert.deepEqual(fs.readdirSync(shared, { recursive: true }).sort(), ["debug", "debug/mara"]);
      assert.equal(fs.readFileSync(kept, "utf8"), "the build of the user\n");
    };
    // The user's own configuration and environment, and an alias in place of nextest.
    const home = temporary(t);
    const alias = `[alias]\nnextest = ["test", "--target-dir", '${shared}', "--"]\n`;
    write(home, { "config.toml": alias + directories });
    Object.assign(project.environment, {
      CARGO_HOME: home,
      CARGO_TARGET_DIR: shared,
      CARGO_BUILD_TARGET_DIR: shared,
      CARGO_BUILD_BUILD_DIR: shared,
    });
    // The places where nextest writes its report.
    for (const where of [
      `[profile.default.junit]\npath = '${kept}'\n`,
      `[store]\ndir = '${shared}'\n${cargo[".config/nextest.toml"]}`,
    ]) {
      project.commit({ ".config/nextest.toml": where });
      const reported = await project.evidence("suite:functional");
      isUnchanged();
      assert.equal(reported.status, 0, reported.output);
    }
    project.commit({ ".config/nextest.toml": cargo[".config/nextest.toml"] });
    const inherited = await project.evidence("suite:functional");
    isUnchanged();
    assert.equal(inherited.status, 0, inherited.output);

    // No setting of a suite is an argument.
    const names = project.runs();
    for (const args of [
      ["--package", "mara", "--target-dir", shared],
      ["--package", "mara", `--target-dir=${shared}`],
      ["--package", "mara", "--config", `build.target-dir='${shared}'`],
    ]) {
      const suites = configured({ functional: { ...debugSuite, args } });
      project.commit({ "reference/blood-evidence.json": suites });
      const redirected = await project.evidence("suite:functional");
      isUnchanged();
      assert.equal(redirected.status, 1, redirected.output);
      assert.match(redirected.stderr, /the suite functional has no setting `args`/);
    }
    const escaping = configured({ "../../functional": debugSuite });
    project.commit({ "reference/blood-evidence.json": escaping });
    const escaped = await project.evidence("tests");
    assert.equal(escaped.status, 1, escaped.output);
    assert.match(escaped.stderr, /"\.\.\/\.\.\/functional" is no name of a suite/);
    assert.deepEqual(project.runs(), names);
    project.commit({ "reference/blood-evidence.json": configured({ functional: debugSuite }) });

    // Git ignores a directory `target/`, but not a link of that name.
    fs.rmSync(path.join(project.directory, "target"), { recursive: true });
    fs.symlinkSync(shared, path.join(project.directory, "target"));
    project.commit();
    const linked = await project.evidence("suite:functional");
    assert.equal(fs.readFileSync(kept, "utf8"), "the build of the user\n");
    assert.equal(linked.status, 1, linked.output);
    assert.match(linked.stderr, /the link target does not lead to a file of the source/);
  });

  // @mara verifies ADR-PORT-PROOF
  test("integration tests that Cargo does not build leave no full proof", async (t) => {
    const project = new Project(t, { [TESTS]: rustTests });
    const unbuilt = await project.evidence();
    assert.equal(unbuilt.status, 1);
    assert.match(unbuilt.stderr, /Cargo builds no test of crates\/mara\/tests/);
    assert.deepEqual(project.runs(), []);
  });

  // @mara verifies ADR-PORT-HOOKS
  test("a suite runs in the profile of its executable", async (t) => {
    const project = new Project(t, {
      "reference/blood-evidence.json": configured({
        wrong: { ...debugSuite, needs: ["release"], profile: "debug" },
      }),
    });
    // The executable alone decides the profile: the full proof above runs the tests of both.
    const wrong = await project.evidence("tests");
    assert.equal(wrong.status, 1);
    assert.match(wrong.stderr, /the suite wrong has no setting `profile`/);
    const ignored = configured({ wrong: { ...debugSuite, ignored: "--release" } });
    project.commit({ "reference/blood-evidence.json": ignored });
    const chosen = await project.evidence("tests");
    assert.equal(chosen.status, 1);
    assert.match(chosen.stderr, /`ignored` of the suite wrong is neither only nor all/);

    // MARA_BIN could name either of two executables.
    for (const [suite, needs] of [
      [debugSuite, ["test", "release"]],
      [releaseSuite, ["release", "test"]],
      [debugSuite, ["addon", "test"]],
    ] as const) {
      project.commit({
        "reference/blood-evidence.json": configured({ wrong: { ...suite, needs } }),
      });
      const conflicting = await project.evidence("tests");
      assert.equal(conflicting.status, 1, needs.join(" "));
      assert.match(conflicting.stderr, /`needs` of the suite wrong is not one executable/);
    }
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a run compares the files that it is given", async (t) => {
    const project = new Project(t);
    const parts = ["test", "release", "addon", "browser"];
    const built = await project.evidence(...parts);
    assert.equal(built.status, 0, built.output);
    const tarball = path.join(temporary(t), "same.tgz");
    fs.copyFileSync(project.pack(), tarball);
    const [release, debug] = ["release", "test"].map((name) =>
      project.file(`artifacts/${name}/mara`),
    );
    const same = await project.evidence(
      ...parts,
      "--package",
      tarball,
      "--artifact",
      `release=${release}`,
    );
    assert.equal(same.status, 0, same.output);

    // An archive without an artifact, beside a valid one.
    const unrelated = path.join(temporary(t), "unrelated.tgz");
    execFileSync("tar", ["-czf", unrelated, "-C", project.directory, "docs"]);
    const beside = await project.evidence(...parts, "--package", tarball, "--package", unrelated);
    assert.equal(beside.status, 1, beside.output);
    assert.match(beside.stderr, /unrelated\.tgz holds no artifact/);
    assert.doesNotMatch(beside.stderr, /same\.tgz/);

    fs.copyFileSync(debug, project.file("artifacts/release/mara"));
    const other = project.pack();
    const refused = [
      [["--package", `${tarball}.absent`], /no file .*\.absent/],
      [["--artifact", `release=${release}.absent`], /no file .*\.absent/],
      [["--artifact", `release=${debug}`], /is not the artifact release that this source builds/],
      [["--package", other], /holds another bin\/mara than this run built/],
    ] as const;
    for (const [args, reason] of refused) {
      const result = await project.evidence("release", ...args);
      assert.equal(result.status, 1, args.join(" "));
      assert.match(result.stderr, reason);
    }
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a package holds an artifact only as a regular file of its own", async (t) => {
    const project = new Project(t);
    const built = await project.evidence("release");
    assert.equal(built.status, 0, built.output);
    const release = project.file("artifacts/release/mara");
    // The right bytes, but at the end of a link, which npm does not install.
    const makers = {
      file: (bin: string) => {
        fs.mkdirSync(bin);
        fs.symlinkSync(release, path.join(bin, "mara"));
      },
      directory: (bin: string) => fs.symlinkSync(path.dirname(release), bin),
      hard: (bin: string) => {
        fs.mkdirSync(bin);
        fs.copyFileSync(release, path.join(bin, "a"));
        fs.linkSync(path.join(bin, "a"), path.join(bin, "mara"));
      },
    };
    const links = temporary(t);
    const linked = Object.entries(makers).map(([name, make]) => {
      write(path.join(links, name), { "package/package.json": "{}" });
      make(path.join(links, name, "package/bin"));
      const file = path.join(links, `${name}.tgz`);
      execFileSync("tar", ["-czf", file, "-C", path.join(links, name), "package"]);
      return file;
    });
    const only = await project.evidence(
      "release",
      ...linked.flatMap((file) => ["--package", file]),
    );
    assert.equal(only.status, 1, only.output);
    for (const name of Object.keys(makers)) {
      assert.ok(only.stderr.includes(`${name}.tgz holds bin/mara as no regular file`), only.stderr);
    }
  });

  // @mara verifies ADR-PORT-PROOF
  test("the tables of a directory join the root table under the same checks", async (t) => {
    const project = new Project(t, {
      "reference/blood-checks.tsv": HEADING,
      "reference/blood-checks/value.tsv": `${HEADING}${CONTRACT}\tblood\t${MARKED}\n`,
    });
    const joined = await project.evidence("tests");
    assert.equal(joined.status, 0, joined.output);
    assert.match(joined.stdout, /Contracts of Rust alone: 1 proven, 0 not/);

    project.commit({
      "reference/blood-checks/again.tsv":
        `${HEADING}${CONTRACT}\tblood\t${MARKED}\n` +
        `mara-engine\tvalue::unknown\tblood\t${MARKED}\n${CONTRACT}\tother\t${MARKED}\n`,
    });
    const wrong = await project.evidence("tests");
    assert.equal(wrong.status, 1);
    assert.match(wrong.stderr, /replacement listed twice: mara-engine value::returns_two blood/);
    assert.match(wrong.stderr, /replacement of no contract: mara-engine value::unknown/);
    assert.match(wrong.stderr, /unknown runner: mara-engine value::returns_two other/);
    project.commit({
      "reference/blood-checks/again.tsv": HEADING,
      "reference/blood-checks/a.txt": "",
    });
    const unread = await project.evidence("tests");
    assert.equal(unread.status, 1);
    assert.match(unread.stderr, /reference\/blood-checks\/a\.txt is no table of checks/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a suite of the hosts has their dependencies and the port's own modules", async (t) => {
    const hosts = `use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn node(script: &str) -> String {
    let mut command = Command::new("node");
    let output = command.arg(workspace().join(script)).arg("--version").output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

// @mara verifies REQ-TWO
#[test]
fn starts_the_tools() {
    assert!(node("node_modules/vitest/vitest.mjs").contains("vitest/"));
    assert!(node("node_modules/typescript/bin/tsc").contains("Version"));
    let package = workspace().join("packages/mara-browser");
    for name in ["souffle.js", "souffle.wasm", "operations.d.ts"] {
        assert!(package.join(name).is_file(), "{name}");
    }
    assert!(workspace().join("target/souffle-2.5/souffle").is_file());
    // The module of the Rust build is absent, so only the selected one can run.
    assert!(!package.join("mara.wasm").exists());
    let module = std::fs::read(std::env::var("MARA_BROWSER_MODULE").unwrap()).unwrap();
    assert!(module.starts_with(b"\\0asm"));
    let script = "WebAssembly.instantiate(fs.readFileSync(process.env.MARA_BROWSER_MODULE), {})
        .then(({ instance }) => console.log(String(instance.exports.mara_value())))";
    let answer = Command::new("node").args(["-e", script]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&answer.stdout), "2\\n", "{answer:?}");
    assert!(Path::new(&std::env::var("MARA_NODE_ADDON").unwrap()).is_file());
}
`;
    const real = (file: string) => fs.readFileSync(path.join(repository, file), "utf8");
    const files = [
      "package.json",
      "pnpm-lock.yaml",
      "pnpm-workspace.yaml",
      "packages/mara-browser/package.json",
      // The smoke run of Soufflé's WebAssembly module imports it.
      "packages/mara-browser/output-limit.js",
      "packages/mara-npm/lib/operations.d.ts",
    ];
    const suite = { ...debugSuite, needs: ["test", "addon", "browser"], filter: "binary(hosts)" };
    const project = withSuites(
      t,
      { hosts: suite },
      {
        ...Object.fromEntries(files.map((file) => [file, real(file)])),
        ".gitignore": real(".gitignore"),
        "crates/mara/tests/hosts.rs": hosts,
        "reference/blood-checks.tsv": `${HEADING}${CONTRACT}\tnextest\tmara::hosts starts_the_tools\n`,
      },
    );
    const passed = await project.evidence("suite:hosts");
    assert.equal(passed.status, 0, passed.output);
    assert.match(passed.stdout, /Cases: 1 of 1 passed/);
    assert.match(passed.stdout, /Contracts of Rust alone: 1 proven, 0 not/);

    // Where the run puts the modules of the browser package.
    const user = path.join(temporary(t), "types.d.ts");
    fs.writeFileSync(user, "// The types of the user\n");
    const types = "packages/mara-browser/operations.d.ts";
    fs.symlinkSync(user, path.join(project.directory, types));
    git(project.directory, project.environment, "add", "--force", types);
    project.commit();
    const linked = await project.evidence("suite:hosts");
    assert.equal(fs.readFileSync(user, "utf8"), "// The types of the user\n");
    assert.equal(linked.status, 1, linked.output);
    assert.match(
      linked.stderr,
      /the link .*operations\.d\.ts does not lead to a file of the source/,
    );
  });
});
