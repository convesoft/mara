// The compiled dependencies that a new worktree takes from the main checkout
// (ADR-COPY-DEPENDENCY-BUILDS), in a disposable repository with Git worktrees. Its build directory
// holds text in place of compiled crates, and stand-ins for `cargo`, `pnpm` and `berth` log their
// calls.

import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { type TestContext, test, vi } from "vitest";
import { environment, temporaryDirectory } from "./support.ts";

const script = (name: string) =>
  fileURLToPath(new URL(`../../../scripts/${name}.sh`, import.meta.url));

const notRoot = () =>
  assert.notEqual(process.geteuid?.(), 0, "root reads files of mode 0: run this test as a user");

function repository(t: TestContext) {
  const directory = fs.realpathSync(temporaryDirectory(t));
  const main = path.join(directory, "main");
  const calls = path.join(directory, "calls");
  const bin = path.join(directory, "bin");
  const left = path.join(directory, "left");
  const env: NodeJS.ProcessEnv = {
    ...environment(directory),
    CALLS: calls,
    LEFT: left,
    TMPDIR: directory,
    PATH: `${bin}:${process.env.PATH}`,
  };
  const git = (cwd: string, ...args: string[]) => execFileSync("git", args, { cwd, env });
  fs.mkdirSync(bin);
  const standIn = (name: string, text: string) =>
    fs.writeFileSync(path.join(bin, name), `#!/bin/sh\n${text}\n`, { mode: 0o755 });
  standIn("berth", 'exec "$@"');
  standIn("cargo", 'echo "cargo $*" >>"$CALLS"; exit "${CARGO_STATUS:-0}"');
  standIn("pnpm", 'echo "pnpm $*" >>"$CALLS"');

  git(directory, "init", "--quiet", "--bare", "--initial-branch=main", "origin.git");
  git(directory, "clone", "--quiet", "origin.git", "main");
  git(main, "checkout", "--quiet", "-B", "main");
  fs.mkdirSync(path.join(main, "crates", "mara"), { recursive: true });
  fs.mkdirSync(path.join(main, "scripts"), { recursive: true });
  fs.writeFileSync(path.join(main, "crates", "mara", "Cargo.toml"), "");
  fs.writeFileSync(
    path.join(main, "scripts", "collect-coverage.sh"),
    `#!/bin/sh
echo "scripts/collect-coverage.sh\${*:+ $*}" >>"$CALLS"
eval "\${DURING:-}"
mkdir -p target/affected && echo x >target/affected/coverage.db
`,
    { mode: 0o755 },
  );
  fs.writeFileSync(path.join(main, ".gitignore"), "target\n");
  git(main, "add", ".");
  git(main, "commit", "--quiet", "--message", "first");
  git(main, "push", "--quiet", "--set-upstream", "origin", "main");

  const debug = path.join(main, "target", "debug");
  const build = (...packages: string[]) => {
    for (const name of packages) {
      fs.mkdirSync(path.join(debug, "build", name), { recursive: true });
      fs.writeFileSync(path.join(debug, "build", name, "out"), "built in main");
    }
    fs.writeFileSync(path.join(debug, ".cargo-build-lock"), "");
  };
  const worktree = (name: string) => {
    const root = path.join(directory, name);
    git(main, "worktree", "add", "--quiet", "--detach", root);
    return root;
  };
  const copy = (root: string) => {
    const result = spawnSync(script("copy-dependency-builds"), {
      cwd: root,
      env,
      encoding: "utf8",
    });
    assert.equal(result.status, 0, result.stderr);
    const from = path.join(root, "target", "debug", "build");
    const names = fs.existsSync(from) ? fs.readdirSync(from) : [];
    const builds = names.map((name) => {
      const out = path.join(from, name, "out");
      return [name, fs.existsSync(out) ? fs.readFileSync(out, "utf8") : "empty"];
    });
    return { builds: Object.fromEntries(builds), said: result.stderr };
  };
  const refresh = (extra: NodeJS.ProcessEnv = {}) => {
    fs.rmSync(calls, { force: true });
    const result = spawnSync(script("refresh-coverage-baseline"), {
      cwd: main,
      env: { ...env, ...extra },
      encoding: "utf8",
    });
    assert.equal(result.status, 0, result.stderr);
    return fs.existsSync(calls) ? fs.readFileSync(calls, "utf8").trim().split("\n") : [];
  };
  const refreshTogether = async (extra: NodeJS.ProcessEnv) => {
    fs.rmSync(calls, { force: true });
    const runs = [1, 2].map(() =>
      spawn(script("refresh-coverage-baseline"), {
        cwd: main,
        env: { ...env, ...extra },
        stdio: "ignore",
      }),
    );
    const ends = await Promise.all(runs.map((run) => once(run, "close")));
    assert.deepEqual(
      ends.map(([status]) => status),
      [0, 0],
    );
    return fs.readFileSync(calls, "utf8").trim().split("\n");
  };
  const lockState = (seconds: number) => {
    const lock = path.join(main, ".git", "refresh-coverage-baseline.lock");
    return spawnSync("flock", ["--wait", `${seconds}`, lock, "true"]).status === 0
      ? "free"
      : "held";
  };
  // Whether the lock is held after a refresh whose pull leaves a process, as a credential daemon.
  const pullLeavesProcess = () => {
    standIn(
      "upload-pack",
      'sleep 60 </dev/null >/dev/null 2>&1 & echo $! >"$LEFT"; exec git-upload-pack "$@"',
    );
    git(main, "config", "remote.origin.uploadpack", "upload-pack");
    refresh();
    const pid = Number(fs.readFileSync(left, "utf8"));
    t.onTestFinished(() => void process.kill(pid));
    return lockState(0);
  };
  // Whether the lock is held after a kill during the pull or the collection, and once that ended.
  const killedDuring = async (step: "pull" | "collection") => {
    const begun = path.join(directory, "begun");
    const end = path.join(directory, "end");
    t.onTestFinished(() => fs.writeFileSync(end, ""));
    const wait = 'echo x >"$BEGUN"; until [ -e "$END" ]; do sleep 0.02; done';
    if (step === "pull") {
      standIn("upload-pack", `${wait}; exec git-upload-pack "$@"`);
      git(main, "config", "remote.origin.uploadpack", "upload-pack");
    }
    const run = spawn(script("refresh-coverage-baseline"), {
      cwd: main,
      env: { ...env, BEGUN: begun, END: end, DURING: step === "collection" ? wait : "" },
      stdio: "ignore",
    });
    await vi.waitFor(() => assert.ok(fs.existsSync(begun)), { timeout: 10_000, interval: 20 });
    const exited = once(run, "exit");
    run.kill("SIGKILL");
    await exited;
    const during = lockState(0);
    fs.writeFileSync(end, "");
    return [during, lockState(10)];
  };
  return {
    debug,
    build,
    worktree,
    copy,
    refresh,
    refreshTogether,
    pullLeavesProcess,
    killedDuring,
  };
}

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a new worktree copies the main checkout's dependencies and no workspace crate", (t) => {
  const { build, worktree, copy } = repository(t);
  build("serde", "wasmtime", "mara");
  assert.deepEqual(copy(worktree("new")).builds, {
    serde: "built in main",
    wasmtime: "built in main",
  });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a worktree that has a debug build keeps it", (t) => {
  const { build, worktree, copy } = repository(t);
  build("serde", "wasmtime");
  const own = worktree("own");
  const serde = path.join(own, "target", "debug", "build", "serde");
  fs.mkdirSync(serde, { recursive: true });
  assert.deepEqual(copy(own), { builds: { serde: "empty" }, said: "" });
  fs.writeFileSync(path.join(serde, "out"), "built here");
  assert.deepEqual(copy(own), { builds: { serde: "built here" }, said: "" });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("nothing is copied while Cargo builds in the main checkout or without its lock", async (t) => {
  notRoot();
  const { debug, build, worktree, copy } = repository(t);
  build("serde");
  const lock = path.join(debug, ".cargo-build-lock");
  const holder = spawn("flock", [lock, "sh", "-c", "echo held; read -r _"], {
    stdio: ["pipe", "pipe", "inherit"],
  });
  t.onTestFinished(() => void holder.kill());
  await once(holder.stdout, "data");
  const root = worktree("new");
  assert.deepEqual(copy(root).builds, {});
  holder.stdin.end();
  await once(holder, "close");
  fs.rmSync(lock);
  assert.deepEqual(copy(root).builds, {});
  fs.writeFileSync(lock, "", { mode: 0 });
  assert.deepEqual(copy(root).builds, {});
  fs.chmodSync(lock, 0o644);
  assert.deepEqual(copy(root).builds, { serde: "built in main" });
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a copy that fails leaves no build and does not fail the setup", (t) => {
  notRoot();
  const { debug, build, worktree, copy } = repository(t);
  build("serde", "wasmtime");
  fs.chmodSync(path.join(debug, "build", "wasmtime", "out"), 0);
  // The copy keeps this mode, which stops the removal of what it has copied.
  fs.writeFileSync(path.join(debug, "build", "wasmtime", "a"), "built in main");
  fs.chmodSync(path.join(debug, "build", "wasmtime"), 0o555);
  t.onTestFinished(() => fs.chmodSync(path.join(debug, "build", "wasmtime"), 0o755));
  const root = worktree("new");
  const { builds, said } = copy(root);
  assert.deepEqual(builds, {});
  assert.match(said, /cannot copy the dependencies that .* built; Cargo will build them/);
  assert.deepEqual(fs.readdirSync(path.join(root, "target")), []);
});

// @mara verifies ADR-COPY-DEPENDENCY-BUILDS
test("a refresh builds the main checkout's tests once", (t) => {
  const { build, refresh } = repository(t);
  const all = [
    "pnpm install --frozen-lockfile",
    "cargo nextest run --workspace --locked --no-run",
    "scripts/collect-coverage.sh",
  ];
  // A build that fails leaves the baseline to be collected.
  assert.deepEqual(refresh({ CARGO_STATUS: "1" }), all);
  // The baseline is current and must stay, but there is no build to copy.
  assert.deepEqual(refresh(), all.slice(1, 2));
  build("serde");
  assert.deepEqual(refresh(), []);
});

const collection = "scripts/collect-coverage.sh";

test("a refresh during which main moves leaves the new commits to the next one", (t) => {
  const { build, refresh } = repository(t);
  build("serde");
  const commit = "git -c user.name=t -c user.email=t@localhost commit --quiet --all --message x";
  const moved = refresh({ DURING: `echo "# x" >>crates/mara/Cargo.toml; ${commit}` });
  assert.ok(moved.includes(collection));
  assert.ok(refresh().includes(collection));
  assert.deepEqual(refresh(), []);
});

test("of two refreshes at once, the second waits and finds the baseline current", async (t) => {
  const { build, refreshTogether } = repository(t);
  build("serde");
  const calls = await refreshTogether({ DURING: "sleep 0.5" });
  assert.equal(calls.filter((call) => call === collection).length, 1);
});

test("a process that the pull leaves behind does not hold the lock", (t) => {
  const { build, pullLeavesProcess } = repository(t);
  build("serde");
  assert.equal(pullLeavesProcess(), "free");
});

test.for(["pull", "collection"] as const)(
  "the %s of a killed refresh keeps the next one waiting",
  async (step, t) => {
    const { build, killedDuring } = repository(t);
    build("serde");
    assert.deepEqual(await killedDuring(step), ["held", "free"]);
  },
);
