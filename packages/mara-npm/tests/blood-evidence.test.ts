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
import { contractResults, identityOf, reportProblems } from "../../../scripts/blood-checks.mjs";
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
      unreached: new Set(unreached),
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
    const checked = await project.evidence("check");
    assert.equal(checked.status, 0, checked.output);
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
  test("older evidence never counts for newer source, whatever its label says", async (t) => {
    const project = new Project(t);
    const passed = await project.evidence("tests", "release");
    assert.equal(passed.status, 0, passed.output);
    project.commit(failing);
    const stale = await project.evidence("check");
    assert.equal(stale.status, 1);
    assert.match(stale.stderr, /stale evidence: it is of/);
    assert.match(stale.stdout, /Contracts of Rust alone: 0 proven, 1 not/);

    // The passing report under the commit and tree of the new source.
    const forge = async (changes: Record<string, unknown> = {}) => {
      project.relabel(changes);
      const forged = await project.evidence("check");
      assert.equal(forged.status, 1);
      assert.doesNotMatch(forged.stderr, /stale evidence: it is of|relabeled/);
      // The report of the older source passed, and has no case for this one.
      assert.match(forged.stdout, /INVALID evidence/);
      assert.match(forged.stdout, /Cases: 0 of 0 passed/);
      assert.match(forged.stdout, /Contracts of Rust alone: 0 proven, 1 not/);
      return forged.stderr;
    };
    const relabeled = await forge();
    assert.match(relabeled, /stale report: `evaluated` is/);
    assert.match(relabeled, /stale report: engine\.returns two reached other source/);
    assert.match(relabeled, /stale artifact: this source builds another release/);
    assert.match(
      await forge({ requested: "full" }),
      /partial evidence is marked as the full proof/,
    );
    fs.rmSync(project.file("blood.json"));
    const absent = await project.evidence("check");
    assert.equal(absent.status, 1);
    assert.match(absent.stderr, /no evidence: blood\.json is missing/);
    const fresh = await project.evidence("tests");
    assert.equal(fresh.status, 1);
    assert.match(fresh.stdout, /Cases: 1 of 2 passed/);
    assert.match(fresh.stdout, /Contracts of Rust alone: 0 proven, 1 not/);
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
    assert.ok(!fs.existsSync(project.file("")));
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

    // Blood gives the passes of the first checkout for the failing source of the second.
    const project = new Project(t, failing);
    const misread = project.blood(store, "test");
    assert.equal(misread.passed, 2);
    assert.equal(misread.failed, 0);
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
  test("a refused run leaves no evidence, not even that of an earlier run", async (t) => {
    const project = new Project(t);
    assert.equal((await project.evidence("tests")).status, 0);
    assert.ok(fs.existsSync(project.file("run.json")));
    const twice = 'namespace engine\n\ntest "is small" { assert true }\n';
    project.commit({ "blood/engine/twice_tests.blood": twice });
    const refused = await project.evidence("tests");
    assert.equal(refused.status, 1);
    assert.match(refused.stderr, /Blood lists no tests/);
    assert.ok(!fs.existsSync(project.file("")));
    const absent = await project.evidence("check");
    assert.equal(absent.status, 1);
    assert.match(absent.stderr, /no evidence in/);
  });

  // @mara verifies ADR-PORT-HOOKS
  test("the release has no hook, the test build has them, and other files are refused", async (t) => {
    const configuration = JSON.parse(sources["reference/blood-evidence.json"]);
    configuration.artifacts.release.build = ["--release", "app.debug.main"];
    configuration.artifacts.test.build = ["--dev", "app.main"];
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
  test("artifacts alone are also evidence of one Blood source", async (t) => {
    const project = new Project(t);
    assert.equal((await project.evidence("release")).status, 0);
    // The executable has the same bytes, because only a test changes.
    const file = "blood/engine/value_tests.blood";
    project.commit({ [file]: sources[file].replace("value() < 10", "value() < 11") });
    project.relabel();
    const stale = await project.evidence("check");
    assert.equal(stale.status, 1);
    assert.match(stale.stderr, /stale evidence: Blood gives another `evaluated` for this source/);
  });

  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a check rebuilds the saved rows from the saved reports", async (t) => {
    const project = new Project(t);
    assert.equal((await project.evidence("tests")).status, 0);
    assert.match(project.gate(), /gate tests-passed: passed/);
    for (const name of ["cases.json", "test-execution.json", "contracts.json"]) {
      const rows = fs.readFileSync(project.file(name), "utf8");
      fs.rmSync(project.file(name));
      const missing = await project.evidence("check");
      assert.equal(missing.status, 1, name);
      assert.match(missing.stderr, new RegExp(`no evidence: ${name} is missing`));
      fs.writeFileSync(project.file(name), JSON.stringify(JSON.parse(rows).slice(1)));
      const other = await project.evidence("check");
      assert.equal(other.status, 1, name);
      assert.match(other.stderr, new RegExp(`${name} has other rows than the saved reports give`));
      fs.writeFileSync(project.file(name), rows);
    }
    const restored = await project.evidence("check");
    assert.equal(restored.status, 0, restored.output);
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
    for (const args of [["release"], ["check"]]) {
      const relative = await project.evidenceFrom(cwd, ...args, "--mara", mara);
      assert.equal(relative.status, 0, relative.output);
    }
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
      for (const part of ["release", "check"]) {
        const absent = await project.evidenceFrom(cwd, part, "--mara", name);
        assert.equal(absent.status, 1, name);
        assert.match(absent.stderr, reason);
      }
    }
    const ended = await project.evidence("check");
    assert.equal(ended.status, 1);
    assert.match(ended.stderr, /a later run started and saved none/);
  });

  // @mara verifies ADR-PORT-REPORTS
  // @mara verifies ADR-TEST-EVIDENCE
  test("a run neither removes the files that it is given nor lets older evidence stand", async (t) => {
    const project = new Project(t);
    const outside = temporary(t);
    const at = (name: string) => path.join(outside, name);
    assert.equal((await project.evidence("release")).status, 0);
    const built = project.file("artifacts/release/mara");
    const bytes = fs.readFileSync(built);
    fs.mkdirSync(at("package/bin"), { recursive: true });
    fs.copyFileSync(built, at("package/bin/mara"));
    execFileSync("tar", ["-czf", at("port.tgz"), "-C", outside, "package"]);
    const packed = await project.evidence("release", "--package", at("port.tgz"));
    assert.equal(packed.status, 0, packed.output);

    // Links into the evidence, from it, and from outside through it to a file that stays.
    fs.symlinkSync(built, at("into"));
    fs.symlinkSync(at("package/bin/mara"), project.file("from"));
    fs.symlinkSync(project.file("from"), at("through"));
    fs.symlinkSync(built, project.file("mara"));
    const before = fs.readdirSync(project.file(""), { recursive: true });
    // A check replaces nothing, so it takes them.
    const inPlace = await project.evidence("check", "--artifact", `release=${at("into")}`);
    assert.equal(inPlace.status, 0, inPlace.output);
    const refused = [
      [["--artifact", `release=${built}`], /needs target\/blood-evidence, which a run replaces/],
      [["--artifact", `release=${at("into")}`], /into needs target\/blood-evidence/],
      [["--artifact", `release=${project.file("from")}`], /from needs target\/blood-evidence/],
      [["--artifact", `release=${at("through")}`], /through needs target\/blood-evidence/],
      [["--package", project.file("packages/port.tgz")], /port\.tgz needs target\/blood-evidence/],
      [["--mara", project.file("mara")], /mara needs target\/blood-evidence/],
      [["--artifact", `test=${at("package/bin/mara")}`], /this run builds no such artifact/],
      [["unknown"], /no part unknown/],
      [["--package", at("absent.tgz")], /no file .*absent\.tgz/],
      [["--unknown"], /Unknown option '--unknown'/],
      [["--package", at("port.tgz"), "--package", at("port.tgz")], /two packages have the same/],
    ] as const;
    for (const [args, reason] of refused) {
      const result = await project.evidence("release", ...args);
      assert.notEqual(result.status, 0, args.join(" "));
      assert.match(result.stderr, reason);
      // The files stay, but the attempt ends what they proved.
      const ended = await project.evidence("check");
      assert.equal(ended.status, 1);
      assert.match(ended.stderr, /a later run started and saved none/);
      assert.deepEqual(fs.readdirSync(project.file(""), { recursive: true }), before);
      assert.deepEqual(fs.readFileSync(built), bytes);
    }
    const beside = () => fs.readdirSync(path.join(project.directory, "target")).sort();
    assert.deepEqual(beside(), ["blood-evidence", "blood-evidence.runs"]);

    fs.symlinkSync(at("package/bin/mara"), at("link"));
    const given = ["--artifact", `release=${at("link")}`, "--package", at("port.tgz")];
    const linked = await project.evidence("release", ...given);
    assert.equal(linked.status, 0, linked.output);
    assert.deepEqual(fs.readFileSync(at("link")), bytes);
    assert.ok(fs.lstatSync(at("link")).isSymbolicLink());
    assert.deepEqual(beside(), ["blood-evidence", "blood-evidence.runs"]);
    assert.equal((await project.evidence("check")).status, 0);

    // With right options, a source that cannot run still ends the older evidence.
    project.commit({ "reference/blood-evidence.json": "{}" });
    const unreadable = await project.evidence("release", ...given);
    assert.equal(unreadable.status, 1);
    assert.match(unreadable.stderr, /`format_version` is not 1/);
    const ended = await project.evidence("check");
    assert.equal(ended.status, 1);
    assert.match(ended.stderr, /a later run started and saved none/);
    assert.deepEqual(fs.readFileSync(at("link")), bytes);
  });

  // @mara verifies ADR-PORT-REPORTS
  test("a run writes to no file that it finds, whatever its name", async (t) => {
    const project = new Project(t);
    const target = path.join(project.directory, "target");
    const kept = path.join(target, "saved-package");
    const text = "user data\n";
    fs.mkdirSync(target, { recursive: true });
    const keepsFilesAt = async (at: string, ended: RegExp) => {
      for (const kind of ["file", "link", "hard link"]) {
        const input = kind === "file" ? at : kept;
        fs.writeFileSync(input, text);
        if (kind === "link") fs.symlinkSync(input, at);
        if (kind === "hard link") fs.linkSync(input, at);
        for (const args of [
          ["--package", input, "--unknown"],
          ["--package", input],
        ]) {
          const refused = await project.evidence("release", ...args);
          assert.notEqual(refused.status, 0);
          for (const file of [input, at]) {
            assert.equal(fs.readFileSync(file, "utf8"), text, `${kind} ${at}`);
          }
          const checked = await project.evidence("check");
          assert.equal(checked.status, 1);
          assert.match(checked.stderr, ended);
        }
        fs.rmSync(at);
      }
    };
    await keepsFilesAt(path.join(target, "blood-evidence.invalid"), /no evidence in/);

    // Where a run cannot leave its marker, the evidence has none and is not valid either.
    assert.equal((await project.evidence("release")).status, 0);
    const runs = path.join(target, "blood-evidence.runs");
    const old = path.join(target, "blood-evidence.old-runs");
    fs.renameSync(runs, old);
    const [marker] = fs.readdirSync(old);
    await keepsFilesAt(runs, /a later run started and saved none/);

    // A link to a directory is not the directory of the runs, and that directory can have files.
    fs.symlinkSync(old, runs);
    const linked = await project.evidence("release");
    assert.equal(linked.status, 1);
    assert.match(linked.stderr, /blood-evidence\.runs is no directory: move it away/);
    assert.deepEqual(fs.readdirSync(old), [marker]);
    fs.rmSync(runs);
    fs.renameSync(old, runs);
    fs.writeFileSync(path.join(runs, "note"), text);
    const beside = await project.evidence("release");
    assert.equal(beside.status, 0, beside.output);
    assert.equal(fs.readFileSync(path.join(runs, "note"), "utf8"), text);
    assert.equal((await project.evidence("check")).status, 0);

    // Evidence without the ID of a run is of none, also when no run is left.
    const saved = project.file("");
    const attempt = project.file("attempt");
    const id = fs.readFileSync(attempt, "utf8");
    fs.rmdirSync(path.join(runs, id));
    for (const other of ["", `${id}\n`, "not a run"]) {
      fs.writeFileSync(attempt, other);
      const unnamed = await project.evidence("check");
      assert.equal(unnamed.status, 1, JSON.stringify(other));
      assert.match(unnamed.stderr, /not of the last run/);
    }

    // Nor does a run replace what is no evidence, in the place of the evidence.
    fs.rmSync(saved, { recursive: true });
    write(project.directory, { "target/blood-evidence/notes.txt": text });
    const directory = await project.evidence("release");
    assert.equal(directory.status, 1);
    assert.match(directory.stderr, /blood-evidence is no evidence of an earlier run/);
    assert.equal(fs.readFileSync(project.file("notes.txt"), "utf8"), text);
    // Another tool can have a run.json, and even a file with the name of the marker.
    const foreign = { "run.json": '{"name":"not Mara"}', "my-work.md": text };
    const candidates: Record<string, string>[] = [foreign, { ...foreign, attempt: id }];
    for (const files of candidates) {
      for (const [name, content] of Object.entries(files)) {
        fs.writeFileSync(project.file(name), content);
      }
      const unowned = await project.evidence("release");
      assert.equal(unowned.status, 1);
      assert.match(unowned.stderr, /blood-evidence is no evidence of an earlier run/);
      for (const [name, content] of Object.entries(files)) {
        assert.equal(fs.readFileSync(project.file(name), "utf8"), content, name);
      }
    }
    fs.rmSync(saved, { recursive: true });
    fs.writeFileSync(path.join(target, "blood-evidence"), text);
    const file = await project.evidence("release");
    assert.equal(file.status, 1);
    assert.equal(fs.readFileSync(path.join(target, "blood-evidence"), "utf8"), text);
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

async function changeDuring(project: Project, phase: string, change: () => void) {
  const { status, stdout, stderr } = await pausedIn(project, ["check"], phase, change);
  assert.equal(status, 1, `${phase}: ${stdout}`);
  assert.doesNotMatch(stdout, /Contracts of Rust alone/);
  return stderr;
}

// Not beside the tests above, whose synchronous commands would delay the pause.
// @mara verifies ADR-PORT-REPORTS
// @mara verifies ADR-TEST-EVIDENCE
test.skipIf(!isInstalled)(
  "a source or evidence that changes during a check is refused",
  async (t) => {
    const project = new Project(t);
    assert.equal((await project.evidence("tests")).status, 0);
    const source = path.join(project.directory, "blood/engine/value.blood");
    const added = path.join(project.directory, "added.txt");
    const [report, rows] = [project.file("blood.json"), project.file("cases.json")];
    const ofSource = /no evidence: the source changed during the run/;
    const ofEvidence = /no evidence: the saved evidence changed during the check/;
    const cases: [string, string, () => void, RegExp][] = [
      ["stores", source, () => write(project.directory, failing), ofSource],
      ["saved-rows", source, () => write(project.directory, failing), ofSource],
      ["rows", added, () => fs.writeFileSync(added, ""), ofSource],
      ["saved-rows", report, () => fs.appendFileSync(report, "\n"), ofEvidence],
      ["rows", rows, () => fs.rmSync(rows), ofEvidence],
    ];
    for (const [phase, file, change, reason] of cases) {
      const before = fs.existsSync(file) ? fs.readFileSync(file) : undefined;
      assert.match(await changeDuring(project, phase, change), reason, `${phase}: ${file}`);
      if (before === undefined) fs.rmSync(file);
      else fs.writeFileSync(file, before);
    }
    const unchanged = await project.evidence("check");
    assert.equal(unchanged.status, 0, unchanged.output);
  },
);

// @mara verifies ADR-PORT-REPORTS
// @mara verifies ADR-TEST-EVIDENCE
test.skipIf(!isInstalled)("only the run that started last saves its evidence", async (t) => {
  const project = new Project(t);
  // Only a run that saves evidence makes a new directory.
  const directory = () => fs.statSync(project.file("")).ino;
  const superseded = /no evidence: a later run started, so this one saves nothing/;
  // Before the earlier run removes older evidence, and before it saves its own.
  for (const phase of ["source", "rows"]) {
    let saved = 0;
    const earlier = await pausedIn(project, ["release"], phase, async () => {
      const later = await project.evidence("release");
      assert.equal(later.status, 0, later.output);
      saved = directory();
    });
    assert.equal(earlier.status, 1, `${phase}: ${earlier.stdout}`);
    assert.match(earlier.stderr, superseded);
    assert.equal(directory(), saved);
    const checked = await project.evidence("check");
    assert.equal(checked.status, 0, checked.output);
  }

  // A later run that fails also ends the earlier one, whose evidence would look like the last.
  const failed = await pausedIn(project, ["release"], "rows", async () => {
    assert.equal((await project.evidence("release", "--unknown")).status, 2);
  });
  assert.equal(failed.status, 1);
  assert.match(failed.stderr, superseded);
  assert.equal((await project.evidence("check")).status, 1);

  // One that is killed leaves its marker, which the next run replaces.
  const killed = await pausedIn(project, ["release"], "rows", (child, scratch) => {
    t.onTestFinished(() => fs.rmSync(scratch, { recursive: true, force: true }));
    child.kill("SIGKILL");
  });
  assert.equal(killed.status, null);
  const abandoned = await project.evidence("check");
  assert.equal(abandoned.status, 1);
  const recovered = await project.evidence("release");
  assert.equal(recovered.status, 0, recovered.output);
  assert.equal((await project.evidence("check")).status, 0);

  const together = await Promise.all([1, 2, 3, 4].map(() => project.evidence("release")));
  const passed = together.filter(({ status }) => status === 0);
  assert.ok(passed.length > 0);
  for (const { status, stderr } of together) if (status !== 0) assert.match(stderr, superseded);
  const target = path.join(project.directory, "target");
  const last = fs.readFileSync(project.file("attempt"), "utf8");
  assert.deepEqual(fs.readdirSync(path.join(target, "blood-evidence.runs")), [last]);
  assert.deepEqual(fs.readdirSync(target).sort(), ["blood-evidence", "blood-evidence.runs"]);
  assert.equal((await project.evidence("check")).status, 0);
});
