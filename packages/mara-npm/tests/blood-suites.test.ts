// The nextest suites of scripts/blood-evidence.mjs (ADR-PORT-REPORTS, ADR-PORT-PROOF): which cases
// count, for which source, and what a run of them needs. The disposable projects have a small Rust
// package `mara`, whose integration tests start the Blood executable with real Cargo and nextest.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, describe, test } from "vitest";
import { coverageProblems, rowProblems, suiteProblems } from "../../../scripts/blood-checks.mjs";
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

const debugSuite = { needs: ["test"], args: ["--package", "mara"], filter: "kind(test)" };
const releaseSuite = {
  needs: ["release"],
  args: ["--release", "--package", "mara"],
  filter: "kind(test)",
};

const configured = (suites: Record<string, unknown>) =>
  JSON.stringify({ ...JSON.parse(sources["reference/blood-evidence.json"]), suites });

const cargo: Record<string, string> = {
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
  const debug = { enabled: [both, debugOnly, other], all: [both, debugOnly, other] };
  const release = { enabled: [both, releaseOnly, other], all: [both, releaseOnly, other] };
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
  const problems = (path: string, ...all: string[]) =>
    rowProblems({
      execution: [{ path, line: 3, suite: "", test: "a", name: "", state: "not_run", missing: "" }],
      unmatched: [],
      ranBloodTests: true,
      complete: true,
      built: { debug: { enabled: [], all }, release: { enabled: [], all: [] } },
    });
  const absent = (path: string) => [`no build has the test: ${path}:3 a`];
  assert.deepEqual(problems(TESTS, "mara::value a"), []);
  assert.deepEqual(problems(TESTS, "mara::value a::case_1"), []);
  assert.deepEqual(problems(TESTS, "mara::value b", "mara::other a"), absent(TESTS));
  // Also when no binary has the name of the file.
  assert.deepEqual(problems(TESTS, "mara::other a"), absent(TESTS));

  const nested = "crates/mara/tests/value/reads/names.rs";
  assert.deepEqual(problems(nested, "mara::value reads::names::a"), []);
  assert.deepEqual(problems(nested, "mara::value reads::names::tests::a::case_1"), []);
  const elsewhere = ["mara::value a", "mara::value reads::a", "mara::names a"];
  assert.deepEqual(problems(nested, ...elsewhere), absent(nested));
  assert.deepEqual(problems("crates/mara/tests/value/main.rs", "mara::value a"), []);
  assert.deepEqual(problems("crates/mara/tests/value/reads/mod.rs", "mara::value reads::a"), []);

  // Any suite can include a file of support/.
  const shared = "crates/mara/tests/support/shared.rs";
  assert.deepEqual(problems(shared, "mara::other inner::a"), []);
  assert.deepEqual(problems(shared, "mara::other b"), absent(shared));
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

    // Cargo compiles neither file, and each has the name of a test that ran.
    const test = "#[test]\nfn needs_a_debug_build() {}\n";
    const orphans = ["crates/mara/tests/orphan/checks.rs", "crates/mara/tests/value/unused.rs"];
    project.commit(Object.fromEntries(orphans.map((file) => [file, test])));
    const uncompiled = await project.evidence("--package", tarball);
    assert.equal(uncompiled.status, 1, uncompiled.output);
    for (const file of orphans) {
      assert.ok(uncompiled.stderr.includes(`no build has the test: ${file}:`), uncompiled.stderr);
    }
    assert.equal(project.json("result.json").complete, false);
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
      "reference/blood-evidence.json": configured({ wrong: { ...debugSuite, needs: ["release"] } }),
    });
    const wrong = await project.evidence("tests");
    assert.equal(wrong.status, 1);
    assert.match(wrong.stderr, /suite wrong tests the release executable in another profile/);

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
  });
});
