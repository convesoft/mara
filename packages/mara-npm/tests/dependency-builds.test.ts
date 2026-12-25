// scripts/copy-dependency-builds.sh (ADR-COPY-DEPENDENCY-BUILDS) in a disposable repository with
// Git worktrees, whose build directories hold text in place of compiled crates.

import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { type TestContext, test } from "vitest";
import { environment, temporaryDirectory } from "./support.ts";

const SCRIPT = fileURLToPath(
  new URL("../../../scripts/copy-dependency-builds.sh", import.meta.url),
);

function repository(t: TestContext) {
  const directory = fs.realpathSync(temporaryDirectory(t));
  const env = environment(directory);
  const main = path.join(directory, "main");
  const git = (...args: string[]) =>
    execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@localhost", ...args], {
      cwd: fs.existsSync(main) ? main : directory,
      env,
    });
  git("init", "--quiet", main);
  fs.mkdirSync(path.join(main, "crates", "mara"), { recursive: true });
  for (const file of [
    "Cargo.lock",
    "Cargo.toml",
    "rust-toolchain.toml",
    "crates/mara/Cargo.toml",
  ]) {
    fs.writeFileSync(path.join(main, file), `${file}\n`);
  }
  git("add", ".");
  git("commit", "--quiet", "--message", "first");
  const worktree = (name: string) => {
    const root = path.join(directory, name);
    git("worktree", "add", "--quiet", "--detach", root);
    return root;
  };
  const build = (root: string, ...packages: string[]) => {
    for (const name of packages) {
      const unit = path.join(root, "target", "debug", "build", name);
      fs.mkdirSync(unit, { recursive: true });
      fs.writeFileSync(path.join(unit, "lib.rlib"), `built in ${path.basename(root)}`);
    }
    fs.writeFileSync(path.join(root, "target", "debug", ".cargo-build-lock"), "");
  };
  const copy = (root: string) => {
    const result = spawnSync(SCRIPT, { cwd: root, env, encoding: "utf8" });
    assert.equal(result.status, 0, result.stderr);
    const from = path.join(root, "target", "debug", "build");
    return Object.fromEntries(
      (fs.existsSync(from) ? fs.readdirSync(from) : [])
        .sort()
        .map((name) => [name, fs.readFileSync(path.join(from, name, "lib.rlib"), "utf8")]),
    );
  };
  return { worktree, build, copy };
}

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a new worktree copies the dependencies of the fullest build and no workspace crate", (t) => {
  const { worktree, build, copy } = repository(t);
  build(worktree("small"), "serde");
  build(worktree("full"), "serde", "wasmtime", "mara");
  assert.deepEqual(copy(worktree("new")), {
    serde: "built in full",
    wasmtime: "built in full",
  });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a build of other dependencies is not copied", (t) => {
  const { worktree, build, copy } = repository(t);
  const other = worktree("other");
  build(other, "serde");
  fs.appendFileSync(path.join(other, "Cargo.lock"), "changed\n");
  assert.deepEqual(copy(worktree("new")), {});
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a worktree that has a debug build keeps it", (t) => {
  const { worktree, build, copy } = repository(t);
  build(worktree("full"), "serde", "wasmtime");
  const own = worktree("own");
  build(own, "serde");
  assert.deepEqual(copy(own), { serde: "built in own" });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a build directory that Cargo has locked is not copied until the build ends", async (t) => {
  const { worktree, build, copy } = repository(t);
  const busy = worktree("busy");
  build(busy, "serde");
  const holder = spawn(
    "flock",
    [path.join(busy, "target", "debug", ".cargo-build-lock"), "sh", "-c", "echo held; read -r _"],
    { stdio: ["pipe", "pipe", "inherit"] },
  );
  t.onTestFinished(() => void holder.kill());
  await once(holder.stdout, "data");
  assert.deepEqual(copy(worktree("new")), {});
  holder.stdin.end();
  await once(holder, "close");
  assert.deepEqual(copy(worktree("next")), { serde: "built in busy" });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a worktree in which Cargo has not built yet is no source", (t) => {
  const { worktree, build, copy } = repository(t);
  const source = worktree("source");
  build(source, "serde");
  const seeded = worktree("seeded");
  copy(seeded);
  fs.rmSync(path.join(source, "target"), { recursive: true });
  assert.deepEqual(copy(worktree("new")), {});
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a worktree that Cargo only checked loses to one that it built", (t) => {
  const { worktree, build, copy } = repository(t);
  const checked = worktree("checked");
  build(checked, "serde", "syn", "wasmtime");
  for (const name of ["serde", "syn", "wasmtime"]) {
    const unit = path.join(checked, "target", "debug", "build", name);
    fs.renameSync(path.join(unit, "lib.rlib"), path.join(unit, "lib.rmeta"));
  }
  build(worktree("built"), "serde");
  assert.deepEqual(copy(worktree("new")), { serde: "built in built" });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a copy that fails leaves no build and does not fail the setup", (t) => {
  const { worktree, build, copy } = repository(t);
  const source = worktree("source");
  build(source, "serde", "wasmtime");
  fs.chmodSync(path.join(source, "target", "debug", "build", "wasmtime", "lib.rlib"), 0);
  const target = worktree("new");
  assert.deepEqual(copy(target), {});
  assert.deepEqual(fs.readdirSync(path.join(target, "target")), []);
});
