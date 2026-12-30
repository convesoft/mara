// scripts/blood-evidence.mjs (ADR-PORT-REPORTS, ADR-PORT-EVIDENCE) in disposable projects, with the
// real Blood compiler, `mara`, Git and npm. Its nextest suites are in blood-suites.test.ts.

import assert from "node:assert/strict";
import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { setTimeout } from "node:timers/promises";
import { describe, test } from "vitest";
import {
  contractResults,
  identityOf,
  reportProblems,
  sourceProblems,
} from "../../../scripts/blood-checks.mjs";
import {
  CONTRACT,
  Project,
  failing,
  isInstalled,
  sources,
  temporary,
  write,
} from "./blood-project.ts";

// @mara verifies ADR-PORT-PROOF
test("a contract is proven only by linked cases that passed and ran the artifact", () => {
  const contract = {
    issue: "mara-aaaaaa",
    mara_ids: "REQ-A,REQ-B",
    rust_suite: "mara",
    rust_test: "wire::reads",
    path: "crates/mara/src/wire.rs",
  };
  const path = "crates/mara/tests/wire.rs";
  const ran = { path, line: 3, suite: "", test: "reads", name: "mara::wire reads", missing: "" };
  const rust = { ...ran, path: contract.path, name: "", state: "unavailable" };
  const link = (id: string) => ({ ...ran, id, state: "pass" });
  const prove = ({
    runner = "nextest",
    state = "pass",
    ids = ["REQ-A", "REQ-B"],
    unreached = [] as string[],
    twice = false,
  } = {}) => {
    const row = { ...ran, state };
    const { problems, results } = contractResults({
      contracts: [contract],
      replacements: [{ rust_suite: "mara", rust_test: "wire::reads", runner, case: ran.name }],
      execution: [rust, row, ...(twice ? [{ ...row, line: 9 }] : [])],
      links: ids.map(link),
      unreached: new Map(unreached.map((name) => [name, "does not run the artifact"])),
      files: new Set([contract.path]),
    });
    assert.deepEqual(problems, []);
    assert.equal(results[0].proven, results[0].why.length === 0);
    return results[0].why;
  };
  assert.deepEqual(prove(), []);
  assert.deepEqual(prove({ ids: ["REQ-A"] }), ["mara::wire reads has no marker for REQ-B"]);
  assert.deepEqual(prove({ state: "skipped" }), ["mara::wire reads is skipped"]);
  assert.deepEqual(prove({ runner: "blood" }), ["mara::wire reads is no blood test"]);
  assert.deepEqual(prove({ twice: true }), ["mara::wire reads fits several tests"]);
  assert.deepEqual(prove({ unreached: [ran.name] }), [
    "mara::wire reads does not run the artifact",
  ]);
});

// @mara verifies ADR-PORT-REPORTS
test("the artifacts of a run need one evaluated source", () => {
  assert.deepEqual(sourceProblems({}), []);
  assert.deepEqual(sourceProblems({ test: { evaluated: "a" }, addon: { evaluated: "a" } }), []);
  assert.deepEqual(sourceProblems({ release: { evaluated: "a" }, browser: { evaluated: "b" } }), [
    "the artifacts are of different source: release of a, browser of b",
  ]);
  for (const evaluated of [undefined, null, ""]) {
    assert.deepEqual(sourceProblems({ addon: { evaluated }, browser: { evaluated } }), [
      "Blood names no evaluated source of the artifact addon",
      "Blood names no evaluated source of the artifact browser",
    ]);
  }
});

/** What is below `directory`: each path with its bytes, and the target of each link. */
const contentsOf = (directory: string) =>
  Object.fromEntries(
    fs
      .readdirSync(directory, { recursive: true, withFileTypes: true })
      .filter((entry) => !entry.isDirectory())
      .map((entry) => {
        const file = path.join(entry.parentPath, entry.name);
        const isLink = entry.isSymbolicLink();
        return [file, isLink ? fs.readlinkSync(file) : fs.readFileSync(file, "base64")];
      }),
  );

describe.skipIf(!isInstalled)("blood-evidence", { concurrent: true }, () => {
  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a full proof needs the packages and holds for its source", async (t) => {
    const project = new Project(t);
    const unpacked = await project.evidence();
    assert.equal(unpacked.status, 1);
    assert.match(unpacked.stderr, /no package holds the artifact release/);

    const passed = await project.evidence("--package", project.pack());
    assert.equal(passed.status, 0, passed.output);
    assert.match(passed.stdout, /Parts: all of the full proof/);
    assert.match(passed.stdout, /Contracts of Rust alone: 1 proven, 0 not/);
    assert.match(project.gate(), /gate tests-passed: passed/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a full proof of failing source fails, also with the packages of older source", async (t) => {
    const project = new Project(t);
    const built = await project.evidence("release", "addon", "browser");
    assert.equal(built.status, 0, built.output);
    assert.match(built.stdout, /PARTIAL evidence, only of release, addon, browser/);
    const tarball = project.pack();
    project.commit(failing);
    const failed = await project.evidence("--package", tarball);
    assert.equal(failed.status, 1);
    assert.match(failed.stderr, /fail: blood\/engine\/value_tests\.blood:4 engine\.returns two/);
    assert.match(failed.stderr, /holds another bin\/mara than this run built/);
    assert.match(failed.stderr, /unproven: mara-engine value::returns_two/);
    assert.match(project.gate(), /gate tests-passed: failed/);
  });

  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a planted report or earlier evidence changes nothing in a run", async (t) => {
    const project = new Project(t);
    const passed = await project.evidence("tests", "release");
    assert.equal(passed.status, 0, passed.output);
    const earlier = project.file("");
    const directory = path.dirname(path.resolve(earlier));
    project.commit(failing);
    // The passing evidence also where a run has its own reports, and as that of the new commit.
    fs.cpSync(earlier, directory, { recursive: true });
    const { commit: _, ...source } = project.json("run.json").source;
    const run = { ...project.json("run.json"), source: { commit: project.head(), ...source } };
    fs.writeFileSync(path.join(directory, "run.json"), JSON.stringify(run));
    const before = contentsOf(directory);

    const fresh = await project.evidence("tests", "release");
    assert.equal(fresh.status, 1);
    assert.match(fresh.stderr, /fail: .* engine\.returns two/);
    assert.match(fresh.stdout, /FAILED run/);
    assert.match(fresh.stdout, /Cases: 1 of 2 passed/);
    assert.match(fresh.stdout, /Contracts of Rust alone: 0 proven, 1 not/);
    const { passed: isPassed, complete, problems } = project.json("result.json");
    assert.deepEqual([isPassed, complete], [false, false]);
    assert.match(problems.join("\n"), /engine\.returns two/);
    assert.notEqual(project.file(""), earlier);
    const after = contentsOf(directory);
    for (const [file, content] of Object.entries(before)) assert.equal(after[file], content, file);
    assert.ok(Object.keys(after).length > Object.keys(before).length);

    // There is no way to have saved evidence judged again.
    const check = await project.evidence("check");
    assert.equal(check.status, 1);
    assert.match(check.stderr, /no part check/);
    assert.deepEqual(contentsOf(directory), after);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a full proof needs a clean tree and every artifact", async (t) => {
    const configuration = JSON.parse(sources["reference/blood-evidence.json"]);
    configuration.artifacts.addon = null;
    const project = new Project(t, {
      "reference/blood-evidence.json": JSON.stringify(configuration),
    });
    const absent = await project.evidence();
    assert.equal(absent.status, 1);
    assert.match(absent.stderr, /has no build of addon/);
    assert.deepEqual(project.runs(), []);
    write(project.directory, failing);
    const dirty = await project.evidence();
    assert.equal(dirty.status, 1);
    assert.match(dirty.stderr, /needs a clean Git tree/);
    // Partial evidence is of the files as they are, under a name of their own.
    const partial = await project.evidence("tests");
    assert.equal(partial.status, 1);
    assert.match(partial.stdout, /\+tree\.[0-9a-f]{40}\+blood\./);
    assert.match(partial.stderr, /fail: .* engine\.returns two/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("only a complete, uncached run of the development build counts", async (t) => {
    const project = new Project(t);
    const store = temporary(t);
    const identity = identityOf(project.blood(store, "test", "--list"));
    const cold = project.blood(store, "test");
    assert.deepEqual(reportProblems(cold, identity), []);
    const withoutCone = structuredClone(cold);
    withoutCone.choices[0].cone = "";
    assert.match(reportProblems(withoutCone, identity).join("\n"), /stale report: .* has no cone/);
    const withOldCone = {
      ...identity,
      cones: { ...identity.cones, [cold.choices[0].name]: "0".repeat(64) },
    };
    assert.match(
      reportProblems(cold, withOldCone).join("\n"),
      /stale report: .* reached other source/,
    );
    const warm = project.blood(store, "test");
    assert.equal(warm.cached, 2);
    assert.match(reportProblems(warm, identity).join("\n"), /cached verdict: engine\.returns two/);
    const problems = (...args: string[]) =>
      reportProblems(project.blood(store, ...args), identity).join("\n");
    assert.match(problems("test", "--release"), /wrong profile: `release` is true/);
    assert.match(problems("test", "--guard"), /wrong profile: `guard`/);
    assert.match(problems("test", "--list"), /wrong profile: `listing` is true/);
    assert.match(problems("test", "-k", "small"), /no result: engine\.returns two/);
    // The same head and generation, and another source.
    write(project.directory, failing);
    const changed = project.blood(store, "test");
    assert.equal(changed.head, cold.head);
    assert.equal(changed.generation, cold.generation);
    const now = identityOf(project.blood(store, "test", "--list"));
    assert.match(reportProblems(cold, now).join("\n"), /stale report: `evaluated`/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("repeated runs agree and never read the store of another checkout", async (t) => {
    const passing = new Project(t);
    const store = temporary(t);
    assert.equal(passing.blood(store, "test").passed, 2);
    const first = await passing.evidence("tests");
    assert.equal(first.status, 0, first.output);
    assert.match(first.stdout, /Cases: 2 of 2 passed, 0 from Blood's cache/);
    const { label } = passing.json("run.json");
    assert.equal((await passing.evidence("tests")).status, 0);
    assert.equal(passing.json("run.json").label, label);

    // Blood 0.0.26+ refuses a store belonging to another checkout; the evidence runner ignores an
    // inherited BLOOD_DB so each run still gets its own store and rejects a diverting wrapper.
    const project = new Project(t, failing);
    const foreign = project.blood(store, "test");
    assert.equal(foreign.ok, false);
    assert.match(foreign.error, /belongs to workspace/);
    project.environment.BLOOD_DB = store;
    const failed = await project.evidence("tests");
    assert.equal(failed.status, 1);
    assert.match(failed.stderr, /fail: .* engine\.returns two/);

    const wrapper = path.join(project.directory, "scripts/blood");
    const start = '#!/bin/sh\ncd "$(dirname "$0")/../blood"\n';
    fs.writeFileSync(wrapper, `${start}exec blood --db '${store}' "$@"\n`, { mode: 0o755 });
    const diverted = await project.evidence("tests");
    assert.equal(diverted.status, 1);
    assert.match(diverted.stderr, /used the store of another run/);
    // One like that of the port, which keeps the store of each checkout in the user's cache.
    const own = 'BLOOD_DB="$XDG_CACHE_HOME/checkout/db" exec blood --frozen "$@"\n';
    fs.writeFileSync(wrapper, start + own);
    const wrapped = await project.evidence("tests");
    assert.equal(wrapped.status, 1);
    assert.match(wrapped.stderr, /fail: .* engine\.returns two/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a test in source that Blood did not run gives no evidence", async (t) => {
    const project = new Project(t);
    const other = 'namespace other\n\ntest "runs nowhere" { assert true }\n';
    project.commit({ "blood/unlisted/other_tests.blood": other });
    const unlisted = await project.evidence("tests");
    assert.equal(unlisted.status, 1);
    assert.match(unlisted.stderr, /unavailable: blood\/unlisted\/other_tests\.blood:3/);
  });

  // @mara verifies ADR-PORT-EVIDENCE
  test("a case that two files could declare gives no evidence", async (t) => {
    const project = new Project(t);
    // Blood ran only one of them.
    const twin = 'namespace engine\n\ntest "returns two" { assert true }\n';
    project.commit({ "blood/unlisted/other_tests.blood": twin });
    const ambiguous = await project.evidence("tests");
    assert.equal(ambiguous.status, 1);
    assert.match(ambiguous.stderr, /unmatched case: ambiguous engine\.returns two/);
  });

  // @mara verifies ADR-PORT-EVIDENCE
  test("a case outside the indexed files gives no evidence", async (t) => {
    const project = new Project(t);
    project.mara("code", "add", "blood");
    const configuration = path.join(project.directory, ".mara/config.toml");
    const indexed = fs.readFileSync(configuration, "utf8");
    const narrow = indexed.replace('["**/*.blood"]', '["blood/app/*.blood"]');
    assert.notEqual(narrow, indexed);
    project.commit({ ".mara/config.toml": narrow });
    const unindexed = await project.evidence("tests");
    assert.equal(unindexed.status, 1);
    assert.match(unindexed.stderr, /unmatched case: no_declaration engine\.returns two/);
  });

  // @mara verifies ADR-TEST-EVIDENCE
  test("a refused run leaves no evidence, and that of an earlier run as it is", async (t) => {
    const project = new Project(t);
    assert.equal((await project.evidence("tests")).status, 0);
    assert.ok(fs.existsSync(project.file("run.json")));
    const before = contentsOf(path.join(project.directory, "target"));
    const twice = 'namespace engine\n\ntest "is small" { assert true }\n';
    project.commit({ "blood/engine/twice_tests.blood": twice });
    const refused = await project.evidence("tests");
    assert.equal(refused.status, 1);
    assert.match(refused.stderr, /Blood lists no tests/);
    assert.doesNotMatch(refused.stdout, /Saved|proven/);
    assert.deepEqual(contentsOf(path.join(project.directory, "target")), before);
    assert.equal(project.runs().length, 1);
  });

  // @mara verifies ADR-PORT-HOOKS
  test("the release has no hook, the test build has them, and other files are refused", async (t) => {
    const configuration = JSON.parse(sources["reference/blood-evidence.json"]);
    configuration.artifacts.release.module = "app.debug.main";
    configuration.artifacts.test.module = "app.main";
    const project = new Project(t);
    const built = await project.evidence("test", "release");
    assert.equal(built.status, 0, built.output);
    const release = path.join(project.directory, "target/release-mara");
    fs.copyFileSync(project.file("artifacts/release/mara"), release);
    const given = await project.evidence("release", "--artifact", `release=${release}`);
    assert.equal(given.status, 0, given.output);
    const debug = path.join(project.directory, "target/debug-mara");
    const again = await project.evidence("test");
    assert.equal(again.status, 0, again.output);
    fs.copyFileSync(project.file("artifacts/test/mara"), debug);
    const other = await project.evidence("release", "--artifact", `release=${debug}`);
    assert.equal(other.status, 1);
    assert.match(other.stderr, /is not the artifact release that this source builds/);

    project.commit({ "reference/blood-evidence.json": JSON.stringify(configuration) });
    const swapped = await project.evidence("test", "release");
    assert.equal(swapped.status, 1);
    assert.match(swapped.stderr, /the artifact release has the hooks MARA_TEST_PAUSE/);
    assert.match(swapped.stderr, /the artifact test has no hook/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("no setting of an artifact changes the profile that its name gives it", async (t) => {
    const project = new Project(t);
    const built = await project.evidence("test", "release");
    assert.equal(built.status, 0, built.output);
    const { artifacts } = project.json("run.json");
    assert.deepEqual(artifacts.test.build, ["build", "--dev", "app.debug.main"]);
    assert.deepEqual(artifacts.release.build, ["build", "--release", "app.main"]);

    const names = project.runs();
    const configuration = JSON.parse(sources["reference/blood-evidence.json"]);
    const packaged = { file: "mara", packaged: "bin/mara" };
    const refused = [
      // scripts/blood takes the last of two profiles.
      [{ build: ["program", "release", "--release", "--dev"], ...packaged }, /no setting `build`/],
      [{ module: "app.main", file: "../../mara" }, /no setting `file`/],
      [{ module: "--dev" }, /neither a `program` nor a `module`/],
      [{ program: "--dev" }, /neither a `program` nor a `module`/],
      [{ program: "release", module: "app.main" }, /neither a `program` nor a `module`/],
      [{}, /neither a `program` nor a `module`/],
    ] as const;
    for (const [release, reason] of refused) {
      const changed = { ...configuration, artifacts: { ...configuration.artifacts, release } };
      project.commit({ "reference/blood-evidence.json": JSON.stringify(changed) });
      const result = await project.evidence("tests");
      assert.equal(result.status, 1, JSON.stringify(release));
      assert.match(result.stderr, reason);
      assert.deepEqual(project.runs(), names);
    }
  });

  // @mara verifies ADR-PORT-PROOF
  test("a contract needs a passing check with its markers", async (t) => {
    const heading = "rust_suite\trust_test\trunner\tcase\n";
    const project = new Project(t, {
      "reference/blood-checks.tsv": `${heading}${CONTRACT}\tblood\tengine.is small\n`,
      "crates/mara-engine/src/value.rs": "#[test]\nfn returns_two() {}\n#[test]\nfn is_new() {}\n",
    });
    const unmarked = await project.evidence("tests");
    assert.equal(unmarked.status, 1);
    assert.match(unmarked.stderr, /Rust-only test without a contract: .*value\.rs is_new/);
    const [contract] = project.json("contracts.json");
    assert.deepEqual(contract.why, ["engine.is small has no marker for REQ-TWO"]);

    project.commit({
      "reference/blood-checks.tsv": heading,
      "crates/mara-engine/src/value.rs": sources["crates/mara-engine/src/value.rs"],
    });
    const planned = await project.evidence("tests");
    assert.equal(planned.status, 0, planned.output);
    assert.match(planned.stdout, /Contracts of Rust alone: 0 proven, 1 not/);
    assert.deepEqual(project.json("contracts.json")[0].why, ["no replacement ran"]);
  });

  // @mara verifies ADR-PORT-PROOF
  test("a test with a harness of its own needs its contract", async (t) => {
    const harness = "crates/mara-engine/tests/diagnostic_memory.rs";
    const project = new Project(t, { [harness]: "fn main() {}\n" });
    const unlisted = await project.evidence("tests");
    assert.equal(unlisted.status, 1);
    assert.match(unlisted.stderr, /Rust-only test without a contract: .*diagnostic_memory/);
    const row = `mara-aaaaaa\tREQ-TWO\tmara-engine::diagnostic_memory\tdiagnostic_memory\t${harness}`;
    const contracts = `${sources[".audit/blood-contracts.tsv"]}${row}\tNo growth\tA Blood test\n`;
    project.commit({ ".audit/blood-contracts.tsv": contracts });
    const listed = await project.evidence("tests");
    assert.equal(listed.status, 0, listed.output);
    assert.match(listed.stdout, /Contracts of Rust alone: 1 proven, 1 not/);
    fs.rmSync(path.join(project.directory, harness));
    const gone = await project.evidence("tests");
    assert.equal(gone.status, 1);
    assert.match(gone.stderr, /contract of no Rust test in source: .*diagnostic_memory/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("artifacts of different source fail the run, whichever they are", async (t) => {
    // Writes an ignored source for the addon alone, so the tree and that file end as they began.
    const wrapper = `#!/bin/sh
cd "$(dirname "$0")/../blood"
value=1
case "$*" in *wasm32*) ;; *cdylib*) value=2 ;; esac
printf 'namespace engine\\n\\npub fn made() -> u64 { %s }\\n' "$value" >engine/made.blood
exec blood --frozen "$@"
`;
    const project = new Project(t, { ".gitignore": "/target/\n/blood/engine/made.blood\n" });
    const file = path.join(project.directory, "scripts/blood");
    fs.writeFileSync(file, wrapper, { mode: 0o755 });
    project.commit();
    const same = await project.evidence("test", "release", "browser");
    assert.equal(same.status, 0, same.output);
    const mixed = await project.evidence("addon", "browser");
    assert.equal(mixed.status, 1);
    assert.match(mixed.stderr, /the artifacts are of different source: addon of \w+, browser of/);
    assert.equal(project.json("result.json").passed, false);
    // Only the last build differs, so its source is not that of the run.
    const changed = await project.evidence("addon");
    assert.equal(changed.status, 1);
    assert.match(changed.stderr, /no evidence: the run changed its own source/);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("the options name files of the caller's directory and commands of PATH", async (t) => {
    const project = new Project(t);
    const cwd = path.join(project.directory, "blood/engine");
    const directories = (process.env.PATH ?? "").split(path.delimiter);
    const installed = directories.map((each) => path.join(each, "mara")).find(fs.existsSync);
    assert.ok(installed);
    const mara = path.relative(cwd, installed);
    assert.ok(mara.startsWith(".."));
    const relative = await project.evidenceFrom(cwd, "release", "--mara", mara);
    assert.equal(relative.status, 0, relative.output);
    const kept = path.join(project.directory, "target/kept");
    fs.copyFileSync(project.file("artifacts/release/mara"), kept);
    const artifact = `release=${path.relative(cwd, kept)}`;
    const same = await project.evidenceFrom(
      cwd,
      "release",
      "--artifact",
      artifact,
      "--mara",
      "mara",
    );
    assert.equal(same.status, 0, same.output);
    const refused = [
      ["./mara", /no executable file \.\/mara/],
      ["../engine", /no executable file \.\.\/engine/],
      ["mara-that-is-absent", /no command mara-that-is-absent on PATH/],
    ] as const;
    for (const [name, reason] of refused) {
      const absent = await project.evidenceFrom(cwd, "release", "--mara", name);
      assert.equal(absent.status, 1, name);
      assert.match(absent.stderr, reason);
    }
  });

  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a run only reads the files that it is given and changes nothing that it finds", async (t) => {
    const project = new Project(t);
    const outside = temporary(t);
    const at = (name: string) => path.join(outside, name);
    assert.equal((await project.evidence("release")).status, 0);
    const built = project.file("artifacts/release/mara");
    write(outside, { "package/package.json": "{}" });
    fs.mkdirSync(at("package/bin"));
    fs.copyFileSync(built, at("package/bin/mara"));
    const tarball = at("port.tgz");
    execFileSync("tar", ["-czf", tarball, "-C", outside, "package"]);
    const packed = await project.evidence("release", "--package", tarball);
    assert.equal(packed.status, 0, packed.output);
    const kept = project.file(`packages/${path.basename(tarball)}`);
    const target = path.join(project.directory, "target");
    const directory = path.join(target, "blood-evidence");

    // Files of the caller, links into earlier evidence and out of it, and what a killed run left.
    fs.symlinkSync(built, at("into"));
    fs.copyFileSync(built, at("mara"));
    fs.symlinkSync(at("mara"), path.join(directory, "from"));
    fs.linkSync(built, path.join(directory, "hard"));
    write(directory, { "notes.txt": "user data\n", "other/run.json": "{}", "a.partial/b": "" });
    const before = [contentsOf(target), contentsOf(outside)];
    const isUnchanged = () => {
      const now = contentsOf(target);
      for (const [file, content] of Object.entries(before[0])) {
        assert.equal(now[file], content, file);
      }
      assert.deepEqual(contentsOf(outside), before[1]);
    };
    const names = project.runs();
    const refused = [
      [["--artifact", `test=${built}`], /this run builds no such artifact/],
      [["unknown"], /no part unknown/],
      [["--package", at("absent.tgz")], /no file .*absent\.tgz/],
      [["--unknown"], /Unknown option '--unknown'/],
      [["--package", tarball, "--package", kept], /two packages have the same/],
    ] as const;
    for (const [args, reason] of refused) {
      const result = await project.evidence("release", ...args);
      assert.notEqual(result.status, 0, args.join(" "));
      assert.match(result.stderr, reason);
      assert.deepEqual(project.runs(), names);
      isUnchanged();
    }
    for (const file of [built, at("into"), path.join(directory, "from")]) {
      const result = await project.evidence("release", "--artifact", `release=${file}`);
      assert.equal(result.status, 0, result.output);
      isUnchanged();
    }
    const again = await project.evidence("release", "--package", kept);
    assert.equal(again.status, 0, again.output);
    isUnchanged();
    assert.equal(project.runs().length, names.length + 4);

    project.commit({ "reference/blood-evidence.json": "{}" });
    const unreadable = await project.evidence("release");
    assert.equal(unreadable.status, 1);
    assert.match(unreadable.stderr, /`format_version` is not 1/);
    isUnchanged();
    assert.equal(project.runs().length, names.length + 4);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a run without a place for its evidence fails and keeps what is there", async (t) => {
    const project = new Project(t);
    write(project.directory, { "target/blood-evidence": "user data\n" });
    const file = await project.evidence("release");
    assert.equal(file.status, 1);
    assert.match(file.stderr, /cannot save evidence/);
    const kept = path.join(project.directory, "target/blood-evidence");
    assert.equal(fs.readFileSync(kept, "utf8"), "user data\n");
  });
});

/**
 * Runs the command with `args` and makes `change` while it is paused in `phase`, which starts with
 * the directory of that name in the scratch directory of the run.
 */
async function pausedIn(
  project: Project,
  args: string[],
  phase: string,
  change: (child: ChildProcess, scratch: string) => unknown,
) {
  const script = path.join(project.directory, "scripts/blood-evidence.mjs");
  const child = spawn(process.execPath, [script, ...args], {
    cwd: project.directory,
    env: project.environment,
    stdio: ["ignore", "pipe", "pipe"],
  });
  let [stdout, stderr] = ["", ""];
  child.stdout.on("data", (chunk) => (stdout += chunk));
  child.stderr.on("data", (chunk) => (stderr += chunk));
  const closed = once(child, "close");
  const cache = process.env.XDG_CACHE_HOME ?? path.join(os.homedir(), ".cache");
  const runs = path.join(cache, "mara-build/blood-evidence");
  // The copy of the source borrows the objects of its project, which tells this run from others.
  const isIn = (run: string) => {
    const borrowed = path.join(runs, run, "source/.git/objects/info/alternates");
    return (
      fs.existsSync(path.join(runs, run, phase)) &&
      fs.existsSync(borrowed) &&
      fs.readFileSync(borrowed, "utf8").includes(project.directory)
    );
  };
  try {
    let found: string | undefined;
    while (found === undefined) {
      assert.equal(child.exitCode, null, `the run ended before ${phase}: ${stderr}`);
      await setTimeout(2);
      if (fs.existsSync(runs)) found = fs.readdirSync(runs).find(isIn);
    }
    child.kill("SIGSTOP");
    await setTimeout(20);
    assert.equal(child.exitCode, null, `the run ended during ${phase}: ${stderr}`);
    assert.equal(stdout, "");
    await change(child, path.join(runs, found));
  } finally {
    child.kill("SIGCONT");
    await closed;
  }
  return { status: child.exitCode, stdout, stderr };
}

// Not beside the tests above, whose synchronous commands would delay the pause.
// @mara verifies ADR-PORT-REPORTS
// @mara verifies ADR-TEST-EVIDENCE
test.skipIf(!isInstalled)(
  "a source or artifact that changes during a run is refused",
  async (t) => {
    const project = new Project(t);
    const source = path.join(project.directory, "blood/engine/value.blood");
    const added = path.join(project.directory, "added.txt");
    const ofSource = /no evidence: the source changed during the run/;
    const cases: [string, string, (scratch: string) => void, RegExp][] = [
      ["stores", source, () => write(project.directory, failing), ofSource],
      ["project", source, () => write(project.directory, failing), ofSource],
      ["project", added, () => fs.writeFileSync(added, ""), ofSource],
      [
        "project",
        source,
        (scratch) => write(path.join(scratch, "source"), failing),
        /no evidence: the run changed its own source/,
      ],
      [
        "project",
        source,
        (scratch) => fs.appendFileSync(path.join(scratch, "evidence/artifacts/release/mara"), "\n"),
        /the artifact release changed/,
      ],
    ];
    for (const [phase, file, change, reason] of cases) {
      const before = fs.existsSync(file) ? fs.readFileSync(file) : undefined;
      const { status, stdout, stderr } = await pausedIn(
        project,
        ["tests", "release"],
        phase,
        (_, scratch) => change(scratch),
      );
      assert.equal(status, 1, `${phase}: ${stdout}`);
      assert.doesNotMatch(stdout, /Contracts of Rust alone/);
      assert.match(stderr, reason, `${phase}: ${file}`);
      if (before === undefined) fs.rmSync(file);
      else fs.writeFileSync(file, before);
    }
    assert.deepEqual(project.runs(), []);
    const unchanged = await project.evidence("tests", "release");
    assert.equal(unchanged.status, 0, unchanged.output);
  },
);

// @mara verifies ADR-PORT-REPORTS
// @mara verifies ADR-TEST-EVIDENCE
test.skipIf(!isInstalled)(
  "runs beside each other or after a killed one save their own",
  async (t) => {
    const project = new Project(t);
    const killed = await pausedIn(project, ["release"], "project", (child, scratch) => {
      t.onTestFinished(() => fs.rmSync(scratch, { recursive: true, force: true }));
      child.kill("SIGKILL");
    });
    assert.equal(killed.status, null);
    assert.deepEqual(project.runs(), []);
    const together = await Promise.all([1, 2, 3, 4].map(() => project.evidence("release")));
    for (const { status, output } of together) assert.equal(status, 0, output);
    const saved = together.map(
      ({ stdout }) => /^Saved: target\/blood-evidence\/(.+)\/$/m.exec(stdout)?.[1],
    );
    assert.equal(new Set(saved).size, 4);
    assert.deepEqual(project.runs(), saved.sort());
  },
);
