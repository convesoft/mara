// What the tests of scripts/blood-evidence.mjs share: disposable projects with the real Blood
// compiler, `mara`, Git and npm. A small workspace stands for the port: an engine, a test and a
// release executable, a shared library and a WebAssembly module.

import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import type { TestContext } from "vitest";
import { git, run } from "./support.ts";

export const repository = path.resolve(import.meta.dirname, "../../..");
export const MARKED = "engine.returns two";
export const CONTRACT = "mara-engine\tvalue::returns_two";

const prints = (command: string, start: string) => {
  const { status, stdout } = spawnSync(command, ["--version"], { encoding: "utf8" });
  return status === 0 && stdout.startsWith(start);
};
// Neither is a dependency of the Rust build, so a machine without them skips these tests.
export const isInstalled = prints("blood", "blood 0.0.25 ") && prints("mara", "mara ");

export const sources: Record<string, string> = {
  ".gitignore": "/target/\n",
  "blood/workspace.blood": 'Workspace { members: ["engine", "app", "abi"], toolchain: "0.0.25" }\n',
  "blood/engine/package.blood": 'Package { name: "engine", caps: [] }\n',
  "blood/engine/value.blood": "namespace engine\n\npub fn value() -> u64 { 2 }\n",
  "blood/engine/value_tests.blood":
    'namespace engine\n\n// @mara verifies REQ-TWO\ntest "returns two" { assert value() == 2 }\n\n' +
    'test "is small" { assert value() < 10 }\n',
  "blood/app/package.blood":
    'Package {\n    name: "app"\n    deps: [Dep { name: "engine", source: .Path { path: "../engine" } }]\n}\n',
  "blood/app/main.blood":
    "namespace app\n\npub fn main() -> u8 needs { std.sys.Stdio } fails { std.sys.IoError } {\n" +
    '    std.sys.Stdio.write_out("${engine.value()}\\n")?\n    0\n}\n',
  "blood/app/debug.blood":
    "namespace app.debug\n\n" +
    "pub fn main() -> u8 needs { std.sys.Stdio, std.sys.Env } fails { std.sys.IoError } {\n" +
    '    if std.sys.Env.var("MARA_TEST_PAUSE") is .Some(at) { std.sys.Stdio.write_out("$at\\n")? }\n' +
    '    std.sys.Stdio.write_out("${engine.value()}\\n")?\n    0\n}\n',
  "blood/abi/package.blood":
    'Package {\n    name: "abi"\n    caps: []\n' +
    '    deps: [Dep { name: "engine", source: .Path { path: "../engine" } }]\n' +
    '    ffi: .Some { value: Ffi { symbols: ["mara_value"] } }\n}\n',
  "blood/abi/abi.blood":
    'namespace abi\n\n@export("mara_value")\npub fn mara_value() -> u64 { engine.value() }\n',
  "crates/mara-engine/src/value.rs": "#[test]\nfn returns_two() {}\n",
  ".audit/blood-contracts.tsv":
    "issue\tmara_ids\trust_suite\trust_test\tpath\tcontract\tplanned_check\n" +
    `mara-aaaaaa\tREQ-TWO\t${CONTRACT}\tcrates/mara-engine/src/value.rs\tTwo is two\tA Blood test\n`,
  "reference/blood-checks.tsv": `rust_suite\trust_test\trunner\tcase\n${CONTRACT}\tblood\t${MARKED}\n`,
  "reference/blood-evidence.json": JSON.stringify({
    format_version: 1,
    artifacts: {
      test: { build: ["--dev", "app.debug.main"], file: "mara" },
      release: { build: ["--release", "app.main"], file: "mara", packaged: "bin/mara" },
      addon: {
        build: ["--release", "--emit", "cdylib", "abi"],
        file: "mara.node",
        packaged: "bin/mara.node",
      },
      browser: {
        build: ["--release", "--target", "wasm32-unknown-unknown", "--emit", "cdylib", "abi"],
        file: "mara.wasm",
        packaged: "browser/mara.wasm",
      },
    },
    suites: {},
  }),
};

const scripts = [
  "blood-evidence.mjs",
  "blood-checks.mjs",
  "blood-process.mjs",
  "blood-saved.mjs",
  "blood-suites.mjs",
];

// Beside no checkout, as a store has to be.
export function temporary(t: TestContext) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "mara-blood-"));
  t.onTestFinished(() => fs.rmSync(directory, { recursive: true, force: true }));
  return directory;
}

export function write(directory: string, files: Record<string, string>) {
  for (const [name, content] of Object.entries(files)) {
    const file = path.join(directory, name);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, content);
  }
}

export class Project {
  readonly directory: string;
  readonly environment: NodeJS.ProcessEnv;

  constructor(t: TestContext, changes: Record<string, string> = {}) {
    this.directory = temporary(t);
    this.environment = {
      ...process.env,
      GIT_CONFIG_GLOBAL: "/dev/null",
      GIT_CONFIG_NOSYSTEM: "1",
      GIT_AUTHOR_NAME: "Test",
      GIT_AUTHOR_EMAIL: "test@example.invalid",
      GIT_COMMITTER_NAME: "Test",
      GIT_COMMITTER_EMAIL: "test@example.invalid",
    };
    this.mara("project", "init", "--template", "lean");
    // The rules of this checkout, which can be newer than those of the installed `mara`.
    const rules = path.join(repository, "crates/mara/templates/lean/rules");
    fs.cpSync(rules, path.join(this.directory, ".mara/rules"), { recursive: true });
    this.mara("code", "add", "rust");
    const item = ["docs/two.mara.md", "--id", "REQ-TWO", "--title", "Two", "--body", "Two is two."];
    this.mara("item", "create", "requirement", ...item, "--field", "status=draft");
    write(this.directory, { ...sources, ...changes });
    for (const name of scripts) {
      write(this.directory, {
        [`scripts/${name}`]: fs.readFileSync(path.join(repository, "scripts", name), "utf8"),
      });
    }
    git(this.directory, this.environment, "init", "--quiet");
    this.commit();
  }

  mara(...args: string[]) {
    const command = ["--no-daemon", ...args];
    return execFileSync("mara", command, { cwd: this.directory, encoding: "utf8" });
  }

  commit(changes: Record<string, string> = {}) {
    write(this.directory, changes);
    git(this.directory, this.environment, "add", "--all");
    git(this.directory, this.environment, "commit", "--quiet", "--message", "test: change it");
  }

  evidence(...args: string[]) {
    return this.evidenceFrom(this.directory, ...args);
  }

  // Runs the command as a caller in the directory `cwd` does.
  evidenceFrom(cwd: string, ...args: string[]) {
    const script = path.join(this.directory, "scripts/blood-evidence.mjs");
    return run(process.execPath, [script, ...args], {
      cwd,
      env: this.environment,
    });
  }

  file(name: string) {
    return path.join(this.directory, "target/blood-evidence", name);
  }

  json(name: string) {
    return JSON.parse(fs.readFileSync(this.file(name), "utf8"));
  }

  // Gives the saved evidence the commit and tree of the source that is here now, and `changes`.
  relabel(changes: Record<string, unknown> = {}) {
    const { directory, environment } = this;
    const parsed = git(directory, environment, "rev-parse", "HEAD", "HEAD^{tree}");
    const [commit, tree] = parsed.split("\n");
    const source = { commit, tree, clean: true };
    const { label: _, source: _source, ...others } = { ...this.json("run.json"), ...changes };
    const text = JSON.stringify({ source, ...others });
    const label = `${commit}+blood.${createHash("sha256").update(text).digest("hex").slice(0, 24)}`;
    fs.writeFileSync(this.file("run.json"), JSON.stringify({ source, ...others, label }));
  }

  blood(store: string, ...args: string[]) {
    const { stdout } = spawnSync("blood", ["--db", store, "--json", ...args], {
      cwd: path.join(this.directory, "blood"),
      encoding: "utf8",
    });
    return JSON.parse(stdout);
  }

  // The gate of the installed `mara` on the rows of the saved evidence.
  gate() {
    const project = path.join(this.directory, "target/gate");
    fs.rmSync(project, { recursive: true, force: true });
    execFileSync("git", ["clone", "--quiet", this.directory, project]);
    const inProject = (args: string[]) =>
      spawnSync("mara", ["--no-daemon", ...args], { cwd: project, encoding: "utf8" });
    assert.equal(inProject(["code", "add", "blood"]).status, 0);
    const rows = this.file("cases.json");
    const inputs = ["--input", `test_case=@${rows}`, "--complete", "test_case"];
    const candidate = ["--input", `candidate=${this.json("run.json").label}`];
    return inProject(["query", "gate", "tests-passed", "--id", "REQ-TWO", ...inputs, ...candidate])
      .stdout;
  }

  // An npm package with the artifacts of the saved evidence.
  pack() {
    const source = path.join(this.directory, "target/package-source");
    fs.rmSync(source, { recursive: true, force: true });
    write(source, { "package.json": '{ "name": "fixture", "version": "0.0.1" }\n' });
    const artifacts = {
      "bin/mara": "release/mara",
      "bin/mara.node": "addon/mara.node",
      "browser/mara.wasm": "browser/mara.wasm",
    };
    for (const [name, artifact] of Object.entries(artifacts)) {
      fs.mkdirSync(path.dirname(path.join(source, name)), { recursive: true });
      fs.copyFileSync(this.file(`artifacts/${artifact}`), path.join(source, name));
    }
    const target = path.join(this.directory, "target");
    execFileSync("npm", ["pack", "--silent", "--pack-destination", target], {
      cwd: source,
      env: { ...this.environment, npm_config_cache: path.join(target, "npm-cache") },
    });
    return path.join(target, "fixture-0.0.1.tgz");
  }
}

export const failing = {
  "blood/engine/value.blood": "namespace engine\n\npub fn value() -> u64 { 3 }\n",
};
