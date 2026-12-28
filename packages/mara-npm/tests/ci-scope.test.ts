// The checks that CI chooses (.github/scripts/integration-scope.sh). A push to `main` of issues
// alone is validated, and any other push, or one whose range is unknown, runs everything. A pull
// request of documents, issues and the agent rules is validated, and a path that the script does
// not know runs everything. A test support file runs the suites that include it.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, test } from "vitest";
import { root } from "../scripts/packages.mjs";
import { environment, outputs, run, temporaryDirectory } from "./support.ts";

const everything = { scope: "full", browser: "true", release: "true", wasm: "true" };
const validation = { scope: "validate", browser: "false", release: "false", wasm: "false" };

// An empty Git repository, and the environment of a run of the script for the event.
function repository(t: TestContext, event: string) {
  const directory = temporaryDirectory(t);
  const cwd = path.join(directory, "repository");
  fs.mkdirSync(cwd);
  const env = environment(directory, { GITHUB_EVENT_NAME: event });
  const git = (...args: string[]) => execFileSync("git", args, { cwd, env, encoding: "utf8" });
  git("init", "--quiet");
  return { cwd, env, git };
}

for (const [event, name, files, base, expected] of [
  ["push", "only issues", [".zban/a.md", ".zban/archive/b.md"], "HEAD~1", validation],
  ["push", "issues and code", [".zban/a.md", "crates/mara/src/main.rs"], "HEAD~1", everything],
  ["push", "only docs, which packages contain", ["docs/index.mara.md"], "HEAD~1", everything],
  ["push", "issues, without a previous commit", [".zban/a.md"], "0".repeat(40), everything],
  ["push", "only the agent rules", ["AGENTS.md"], "HEAD~1", everything],
  ["pull_request", "only the agent rules", ["AGENTS.md"], "HEAD~1", validation],
  [
    "pull_request",
    "the agent rules, documents and issues",
    ["AGENTS.md", "docs/index.mara.md", ".zban/a.md"],
    "HEAD~1",
    validation,
  ],
  [
    "pull_request",
    "the agent rules and a workflow",
    ["AGENTS.md", ".github/workflows/ci.yml"],
    "HEAD~1",
    everything,
  ],
  [
    "pull_request",
    "a file named like the agent rules in a directory",
    ["packages/AGENTS.md"],
    "HEAD~1",
    everything,
  ],
  ["pull_request", "another file of the root", ["README.md"], "HEAD~1", everything],
] as const) {
  test(`a ${event} of ${name} runs the checks of scope ${expected.scope}`, async (t) => {
    const { cwd, env, git } = repository(t, event);
    git("commit", "--quiet", "--allow-empty", "--message", "base");
    for (const file of files) {
      fs.mkdirSync(path.dirname(path.join(cwd, file)), { recursive: true });
      fs.writeFileSync(path.join(cwd, file), "changed\n");
    }
    git("add", ".");
    git("commit", "--quiet", "--message", "push");
    const BASE = base === "HEAD~1" ? git("rev-parse", base).trim() : base;

    const result = await run("integration-scope.sh", [], { cwd, env: { ...env, BASE } });
    assert.equal(result.status, 0, result.output);
    assert.deepEqual(outputs(env), { suites: "", ...expected });
  });
}

const tests = "crates/mara/tests";
const support = `${tests}/support`;
const fallback = { scope: "affected", suites: "", browser: "true", release: "true", wasm: "false" };

// The outputs for a pull request that changes `files` of a repository that holds `tree`. A file
// without contents is deleted.
async function selected(
  t: TestContext,
  tree: Record<string, string>,
  files: Record<string, string | undefined>,
): Promise<Record<string, string>> {
  const { cwd, env, git } = repository(t, "pull_request");
  const commit = (changes: Record<string, string | undefined>) => {
    for (const [file, contents] of Object.entries(changes)) {
      const target = path.join(cwd, file);
      if (contents === undefined) {
        fs.rmSync(target);
        continue;
      }
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, contents);
    }
    git("add", ".");
    git("commit", "--quiet", "--message", "change");
    return git("rev-parse", "HEAD").trim();
  };
  const BASE = commit(tree);
  commit(files);
  const result = await run("integration-scope.sh", [], { cwd, env: { ...env, BASE } });
  assert.equal(result.status, 0, result.output);
  const values = outputs(env);
  // The script writes the suites in no fixed order.
  values.suites = values.suites.split(" ").sort().join(" ");
  return values;
}

// The suites that include a file come from resolving each quoted path against the directory of the
// file that holds it, so this test knows no suite by name. The script may select more, and the
// fallback covers every suite, but a suite that it misses fails the test.
// @mara verifies ADR-TEST-SUPPORT-MODULES
test("a change to any support file of this checkout runs the suites that include it", async (t) => {
  const tree: Record<string, string> = {};
  const users = new Map<string, Set<string>>();
  for (const entry of fs.readdirSync(path.join(root, tests), {
    recursive: true,
    withFileTypes: true,
  })) {
    const file = path.relative(root, path.join(entry.parentPath, entry.name));
    if (!entry.isFile() || file.startsWith(`${tests}/fixtures/`)) continue;
    tree[file] = fs.readFileSync(path.join(root, file), "utf8");
    const user = file
      .slice(tests.length + 1)
      .split("/")[0]
      .replace(/\.rs$/, "");
    // Support files quote names in backticks only in comments.
    const quotes = user === "support" ? /[^\s"'`]+(?=["'])/g : /[^\s"'`]+(?=["'`])/g;
    for (const [quoted] of tree[file].matchAll(quotes)) {
      const target = path.join(path.dirname(file), quoted);
      users.set(target, (users.get(target) ?? new Set()).add(user));
    }
  }
  const files = Object.keys(tree).filter((file) => file.startsWith(`${support}/`));
  assert.notEqual(files.length, 0);
  for (const file of files) {
    const { scope, suites: actual } = await selected(t, tree, { [file]: `${tree[file]}\n` });
    if (scope === "affected") continue;
    assert.equal(scope, "suites", file);
    const missed = [...(users.get(file) ?? [])].filter((user) => !actual.split(" ").includes(user));
    assert.deepEqual(missed, [], `${file} runs only ${actual}`);
  }
});

const include = (file: string) => `#[path = "../support/${file}"]\nmod shared;\n`;
const suites = {
  // A path of a project that a test writes is no include of the support file of that name.
  [`${tests}/daemon/main.rs`]: `${include("shared.rs")}const RULES: &str = ".mara/rules/unused.rs";\n`,
  [`${tests}/facts/main.rs`]: `const FACTS: &str = include_str!("../support/facts.dl");\n`,
  [`${tests}/hosts/main.rs`]: "",
  [`${tests}/hosts/node/facts.test.ts`]: [
    "new URL('../../support/facts.dl', import.meta.url);",
    `\`\${root}/${support}/nested/shared.rs\`;`,
  ].join("\n"),
  [`${tests}/mcp/main.rs`]: include("inner.rs"),
  [`${tests}/results/main.rs`]: include("nested/shared.rs"),
  [`${tests}/init.rs`]: `#[path = "support/shared.rs"]\nmod shared;\n`,
  [`${tests}/performance/main.rs`]: include("counts.rs"),
  [`${support}/shared.rs`]:
    "//! A comment that names `shared.rs` and `facts.dl` includes neither.\n",
  [`${support}/facts.dl`]: "",
  [`${support}/counts.rs`]: "",
  [`${support}/unused.rs`]: "",
  [`${support}/inner.rs`]: "",
  [`${support}/nested/shared.rs`]: "",
  [`${support}/outer.rs`]: `#[path = "./inner.rs"]\nmod inner;\n`,
};
const only = (names: string, extra = {}) => ({
  scope: "suites",
  suites: names,
  browser: "false",
  release: "false",
  wasm: "false",
  ...extra,
});

for (const [name, files, expected] of [
  ["a support file runs its suites", { "shared.rs": "//" }, only("daemon init")],
  [
    "a support file in a directory runs its own suites",
    { "nested/shared.rs": "//" },
    only("hosts results", { browser: "true" }),
  ],
  [
    "a support file of the hosts needs the browser",
    { "facts.dl": "a" },
    only("facts hosts", { browser: "true" }),
  ],
  [
    "a support file of the performance suite runs the optimized tests",
    { "counts.rs": "//" },
    only("performance", { release: "true" }),
  ],
  [
    "two support files run the suites of both",
    { "shared.rs": "//", "facts.dl": "a" },
    only("daemon facts hosts init", { browser: "true" }),
  ],
  [
    "a support file that no suite includes falls back to the affected tests",
    { "unused.rs": "//" },
    fallback,
  ],
  [
    "a support file that a suite and another support file include falls back",
    { "inner.rs": "//" },
    fallback,
  ],
  [
    "a deleted support file falls back, though a suite still names it",
    { "shared.rs": undefined },
    fallback,
  ],
  ["a renamed support file falls back", { "unused.rs": undefined, "-1.txt": "" }, fallback],
] as const) {
  // @mara verifies ADR-TEST-SUPPORT-MODULES
  test(`on a pull request, ${name}`, async (t) => {
    const changes = Object.fromEntries(
      Object.entries(files).map(([file, contents]) => [`${support}/${file}`, contents]),
    );
    assert.deepEqual(await selected(t, suites, changes), expected);
  });
}
