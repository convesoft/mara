// When a refresh of the coverage baseline counts as done and when CI publishes it. Pull requests
// do not run .github/workflows/coverage.yml, so this runs the script of its publish step.

import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, test } from "vitest";
import { root } from "../scripts/packages.mjs";
import { environment, temporaryDirectory } from "./support.ts";

const refusal = "Error: refusing to overwrite stored coverage\n";
const passed = "     Summary [   1.204s] 6 tests run: 6 passed, 771 skipped\n";
const failed = "     Summary [   1.204s] 6 tests run: 5 passed, 1 failed, 771 skipped\n";
const outputs: [string, string, boolean][] = [
  ["every test passed", passed + refusal, true],
  ["one test passed", passed.replace("6 tests run: 6", "1 test run: 1") + refusal, true],
  [
    "the summary is coloured",
    passed.replace("Summary", "\x1b[32;1mSummary\x1b[0m").replace(/6/g, "\x1b[1m6\x1b[0m") +
      refusal,
    true,
  ],
  ["a test failed", failed + refusal, false],
  ["the last of two summaries has a failed test", passed + failed + refusal, false],
  ["the run was cancelled", passed.replace("6 tests run: 6", "2/6 tests run: 2") + refusal, false],
  ["no test ran", refusal, false],
  ["cargo-affected failed otherwise", passed, false],
];

// A repository with one commit on `main` that its origin has too.
function repository(t: TestContext) {
  const directory = fs.realpathSync(temporaryDirectory(t));
  const main = path.join(directory, "main");
  const bin = path.join(directory, "bin");
  const env: NodeJS.ProcessEnv = {
    ...environment(directory),
    TMPDIR: directory,
    PATH: `${bin}${path.delimiter}${process.env.PATH}`,
  };
  const git = (...args: string[]) =>
    execFileSync("git", args, { cwd: main, env, encoding: "utf8" }).trim();
  const commit = (file: string) => {
    fs.mkdirSync(path.dirname(path.join(main, file)), { recursive: true });
    fs.writeFileSync(path.join(main, file), "");
    git("add", ".");
    git("commit", "--quiet", "--message", file);
    git("push", "--quiet", "origin", "main");
    return git("rev-parse", "HEAD");
  };
  fs.mkdirSync(bin);
  fs.mkdirSync(path.join(main, "scripts"), { recursive: true });
  git("init", "--quiet", "--initial-branch=main");
  git("init", "--quiet", "--bare", "../origin.git");
  git("remote", "add", "origin", "../origin.git");
  fs.writeFileSync(path.join(main, ".gitignore"), "target\n");
  fs.writeFileSync(
    path.join(main, "scripts", "collect-coverage.sh"),
    `#!/bin/sh
if [ "$1" = --full ]; then
  mkdir -p target/affected
  echo full >target/affected/coverage.db
  exit 0
fi
eval "\${DURING:-}"
cat "$OUTPUT"
exit 1
`,
    { mode: 0o755 },
  );
  const first = commit("code");
  git("branch", "--quiet", "--set-upstream-to=origin/main");
  return { directory, main, bin, env, git, commit, first };
}

// Runs the refresh with a collection that fails with this output and keeps the baseline.
function refresh(
  { directory, main, bin, env }: ReturnType<typeof repository>,
  output: string,
  scripts = path.join(root, "scripts"),
  during = "",
) {
  const affected = path.join(main, "target", "affected");
  fs.mkdirSync(affected, { recursive: true });
  fs.writeFileSync(path.join(affected, "coverage.db"), "db");
  fs.writeFileSync(path.join(directory, "output"), output);
  const standIn = (name: string, text: string) =>
    fs.writeFileSync(path.join(bin, name), `#!/bin/sh\n${text}\n`, { mode: 0o755 });
  standIn("berth", 'exec "$@"');
  standIn("cargo", "exit 0");
  standIn("pnpm", "exit 0");
  const script = path.join(scripts, "refresh-coverage-baseline.sh");
  const result = spawnSync(script, {
    cwd: main,
    env: { ...env, OUTPUT: path.join(directory, "output"), SCRIPTS: scripts, DURING: during },
    encoding: "utf8",
  });
  return { ...result, done: fs.existsSync(path.join(affected, "refreshed-commit")) };
}

for (const [name, output, kept] of outputs) {
  test(`a refresh that fails is ${kept ? "done" : "not done"} when ${name}`, (t) => {
    const result = refresh(repository(t), output);
    assert.deepEqual([result.status, result.done], kept ? [0, true] : [1, false], result.stderr);
  });
}

test("a refresh collects every test when a failed refresh loses the baseline", (t) => {
  const checkout = repository(t);
  const result = refresh(
    checkout,
    passed + refusal,
    path.join(root, "scripts"),
    "rm -f target/affected/coverage.db",
  );
  assert.deepEqual([result.status, result.done], [0, true], result.stderr);
  assert.equal(
    fs.readFileSync(path.join(checkout.main, "target", "affected", "coverage.db"), "utf8").trim(),
    "full",
  );
});

test("a refresh ends as usual when the worktree of its script is removed during it", (t) => {
  const checkout = repository(t);
  const scripts = path.join(checkout.directory, "scripts");
  fs.mkdirSync(scripts);
  for (const name of ["refresh-coverage-baseline.sh", "coverage-baseline-kept.sh"])
    fs.copyFileSync(path.join(root, "scripts", name), path.join(scripts, name));
  const result = refresh(checkout, passed + refusal, scripts, 'rm -r "$SCRIPTS"');
  assert.ok(!fs.existsSync(scripts));
  assert.deepEqual([result.status, result.done], [0, true], result.stderr);
});

test("a refresh leaves a checkout alone that has changes or is on another branch", (t) => {
  const checkout = repository(t);
  const skipped = () => {
    const result = refresh(checkout, passed + refusal);
    assert.deepEqual([result.status, result.done], [0, false], result.stderr);
    assert.match(result.stderr, /is not on a clean main; nothing collected/);
  };
  const change = path.join(checkout.main, "change");
  fs.writeFileSync(change, "");
  skipped();
  fs.rmSync(change);
  checkout.git("switch", "--quiet", "--create", "other");
  // On another branch the state of the tree does not matter, so Git need not be able to tell it.
  checkout.git("config", "status.showUntrackedFiles", "unknown");
  skipped();
});

test("a refresh ends with Git's error when Git cannot tell whether the checkout is clean", (t) => {
  const checkout = repository(t);
  checkout.git("config", "status.showUntrackedFiles", "unknown");
  const result = refresh(checkout, passed + refusal);
  assert.notEqual(result.status, 0);
  assert.ok(!result.done);
  assert.match(result.stderr, /fatal: bad config variable 'status.showuntrackedfiles'/);
});

const workflow = fs.readFileSync(path.join(root, ".github", "workflows", "coverage.yml"), "utf8");
const publishStep =
  workflow
    .match(
      /^ {6}- name: Decide whether to publish\n(?: {8}.*\n)*? {8}run: \|\n((?: {10}.*\n)+)/m,
    )?.[1]
    .replace(/^ {10}/gm, "") ?? assert.fail("coverage.yml has no step that decides to publish");

// Runs the step for a push of the commit, as GitHub runs a step with `shell: bash`.
function publish({ directory, main, env }: ReturnType<typeof repository>, sha: string) {
  const output = path.join(directory, "github-output");
  fs.writeFileSync(output, "");
  const args = ["--noprofile", "--norc", "-eo", "pipefail", "-c", publishStep];
  const result = spawnSync("bash", args, {
    cwd: main,
    env: {
      ...env,
      GITHUB_EVENT_NAME: "push",
      GITHUB_RUN_ATTEMPT: "1",
      GITHUB_REF: "refs/heads/main",
      GITHUB_SHA: sha,
      GITHUB_OUTPUT: output,
    },
    encoding: "utf8",
  });
  return { ...result, go: fs.readFileSync(output, "utf8") === "go=true\n" };
}

test("a refresh publishes its baseline only while main holds the same code", (t) => {
  const checkout = repository(t);
  const { commit, first } = checkout;
  assert.ok(publish(checkout, first).go);
  commit(".zban/issue.md");
  assert.ok(publish(checkout, first).go, "a commit of issues alone does not count");
  commit("more-code");
  const result = publish(checkout, first);
  assert.deepEqual([result.status, result.go], [0, false], result.stderr);
  assert.match(result.stdout, /with other code than/);
});

test("the publish step fails when Git cannot compare the commit with main", (t) => {
  const missing = "1".repeat(40);
  const result = publish(repository(t), missing);
  assert.equal(result.status, 128, result.stdout);
  assert.ok(!result.go);
  assert.match(result.stderr, new RegExp(`cannot compare ${missing} with main`));
});
