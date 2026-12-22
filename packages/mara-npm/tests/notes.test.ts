import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { root } from "../scripts/packages.mjs";
import { environment, git, run, startGitHub, temporaryDirectory } from "./support.ts";

// Nx needs a GitHub URL for links. Only the local bare repository handles Git traffic.
// Resolve the production boundary to the corresponding commit in the synthetic history.
const gitStub = `#!/bin/sh
case "$*" in
  "remote get-url origin") echo git@github.localhost:o/r.git; exit 0 ;;
  "rev-parse --verify d7f0e738d7fba71b71ebe86c336e8c9ab5d07480") echo "$BOUNDARY"; exit 0 ;;
  push*) echo "$*" >>"$PUSHES" ;;
esac
PATH="$ORIGINAL_PATH" exec git "$@"
`;

test("stable notes match the preview across publication and recovery", async (t) => {
  const directory = temporaryDirectory(t);
  const cwd = path.join(directory, "checkout");
  const origin = path.join(directory, "origin.git");
  const github = await startGitHub(t);
  const bin = path.join(directory, "bin");
  fs.mkdirSync(bin);
  fs.writeFileSync(path.join(bin, "git"), gitStub, { mode: 0o755 });
  const pushes = path.join(directory, "pushes");
  const env = environment(directory, {
    ...github.env,
    ORIGINAL_PATH: process.env.PATH,
    PATH: `${bin}:${process.env.PATH}`,
    PUSHES: pushes,
    NX_DAEMON: "false",
    NX_USE_LOCAL: "true",
    NO_PROXY: "127.0.0.1",
  });
  const repo = (...args: string[]) => git(cwd, env, ...args);
  git(directory, env, "init", "-q", "-b", "main", cwd);
  git(directory, env, "init", "-q", "--bare", origin);
  repo("remote", "add", "origin", origin);
  function commit(author: string, message: string) {
    git(cwd, { ...env, GIT_AUTHOR_NAME: author }, "commit", "-q", "--allow-empty", "-m", message);
  }
  commit("Legacy", "chore: release");
  repo("tag", "v0.3.0");
  commit("Legacy", "feat: old feature");
  commit("Legacy", "fix: old boundary");
  env.BOUNDARY = repo("rev-parse", "HEAD");
  commit("Ada Example", "feat: rewrite");
  repo("tag", "v0.4.0-rc.1");
  commit("Ben Example", "fix: between candidates");
  repo("tag", "v0.4.0-rc.2");
  commit("Cy Example", "perf: after the candidates");
  env.SHA = repo("rev-parse", "HEAD");

  const { release } = JSON.parse(fs.readFileSync(path.join(root, "nx.json"), "utf8"));
  release.changelog.workspaceChangelog.createRelease = {
    provider: "github-enterprise-server",
    hostname: "github.localhost",
    apiBaseUrl: env.http_proxy,
  };
  fs.mkdirSync(path.join(cwd, "node_modules"));
  fs.symlinkSync(path.join(root, "node_modules/nx"), path.join(cwd, "node_modules/nx"));
  fs.writeFileSync(
    path.join(bin, "pnpm"),
    `#!/bin/sh
[ "$1" = nx ] || exit 1
shift
exec node node_modules/nx/dist/bin/nx.js "$@"
`,
    { mode: 0o755 },
  );
  fs.mkdirSync(path.join(cwd, ".github", "scripts"), { recursive: true });
  const renderer = ".github/scripts/release-notes.cjs";
  fs.copyFileSync(path.join(root, renderer), path.join(cwd, renderer));
  fs.writeFileSync(path.join(cwd, "nx.json"), JSON.stringify({ analytics: false, release }));
  fs.writeFileSync(path.join(cwd, "package.json"), JSON.stringify({ name: "mara", nx: {} }));

  async function notes(version: string, ...args: string[]) {
    const result = await run("release-tag.sh", args, {
      cwd,
      env: { ...env, VERSION: version, TAG: `v${version}` },
    });
    assert.equal(result.status, 0, result.output);
    return result.stdout;
  }
  // With the same history Nx starts another stable version at v0.3.0 and an RC at rc.2.
  const other = await notes("0.4.1", "--dry-run");
  assert.match(other, /old feature/);
  assert.doesNotMatch(other, /Upgrading from/);
  const rc = await notes("0.4.0-rc.3", "--dry-run");
  assert.match(rc, /after the candidates/);
  assert.doesNotMatch(rc, /Upgrading from|between candidates|rewrite|old feature/);

  const tag = "v0.4.0";
  const preview = await notes("0.4.0", "--dry-run");
  assert.equal(github.notes(tag), undefined);
  assert.equal(repo("ls-remote", "origin"), "");
  await notes("0.4.0");
  const published = github.notes(tag) ?? "";
  assert.equal(
    preview
      .split("\n")
      .filter((line) => line.startsWith("+"))
      .map((line) => line.slice(2))
      .join("\n"),
    published,
    preview,
  );
  assert.ok(published.startsWith("## 0.4.0\n"));
  assert.doesNotMatch(published, /Legacy|old feature|old boundary|@example\.invalid/);
  for (const text of [
    "rewrite",
    "between candidates",
    "after the candidates",
    "Ada Example",
    "Ben Example",
    "Cy Example",
    "Node 26.1.0 or later",
    "Linux x64 or arm64 with glibc 2.35 or later",
    "macOS arm64",
    "@convesoft/mara@0.3.0",
    "unconverted",
    "v0.4.0/docs/migration.mara.md#steps",
    "Stop all 0.3.0 clients",
    "back up untracked",
    "mara project convert",
    "restore omitted checks and links",
    "mara schema validate",
    "mara project validate",
    "separate commit",
  ]) {
    assert.ok(published.includes(text), text);
  }

  const tagObject = repo("rev-parse", `refs/tags/${tag}`);
  github.removeRelease(tag);
  await notes("0.4.0");
  assert.equal(github.notes(tag), published);
  github.release(tag, { body: "edited notes" });
  await notes("0.4.0");
  assert.equal(github.notes(tag), "edited notes");
  assert.equal(github.log.filter((line) => line.startsWith("POST")).length, 2);
  assert.ok(!github.log.some((line) => line.startsWith("CONNECT")));
  assert.equal(fs.readFileSync(pushes, "utf8").trim().split("\n").length, 1);
  assert.deepEqual(repo("ls-remote", "origin").split("\n"), [
    `${tagObject}\trefs/tags/${tag}`,
    `${env.SHA}\trefs/tags/${tag}^{}`,
  ]);
});
