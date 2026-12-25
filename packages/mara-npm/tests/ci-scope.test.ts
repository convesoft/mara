// The checks that CI chooses (.github/scripts/integration-scope.sh). A push to `main` of issues
// alone is validated, and any other push, or one whose range is unknown, runs everything. A pull
// request of documents, issues and the agent rules is validated, and a path that the script does
// not know runs everything.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { environment, outputs, run, temporaryDirectory } from "./support.ts";

const everything = { scope: "full", browser: "true", release: "true", wasm: "true" };
const validation = { scope: "validate", browser: "false", release: "false", wasm: "false" };

for (const [event, name, files, base, expected] of [
  ["push", "only issues", [".zban/a.md", ".zban/archive/b.md"], "HEAD~1", validation],
  ["push", "issues and code", [".zban/a.md", "crates/mara/src/main.rs"], "HEAD~1", everything],
  ["push", "only docs, which packages contain", ["docs/index.mara.md"], "HEAD~1", everything],
  ["push", "issues, without a previous commit", [".zban/a.md"], "0".repeat(40), everything],
  ["push", "only the agent rules", ["AGENTS.md"], "HEAD~1", everything],
  ["pull_request", "only the agent rules", ["AGENTS.md"], "HEAD~1", validation],
  ["pull_request", "the agent rules, documents and issues", ["AGENTS.md", "docs/index.mara.md", ".zban/a.md"], "HEAD~1", validation],
  ["pull_request", "the agent rules and a workflow", ["AGENTS.md", ".github/workflows/ci.yml"], "HEAD~1", everything],
  ["pull_request", "a file named like the agent rules in a directory", ["packages/AGENTS.md"], "HEAD~1", everything],
  ["pull_request", "another file of the root", ["README.md"], "HEAD~1", everything],
] as const) {
  test(`a ${event} of ${name} runs the checks of scope ${expected.scope}`, async (t) => {
    const directory = temporaryDirectory(t);
    const cwd = path.join(directory, "repository");
    fs.mkdirSync(cwd);
    const env = environment(directory, { GITHUB_EVENT_NAME: event });
    const git = (...args: string[]) => execFileSync("git", args, { cwd, env, encoding: "utf8" });
    git("init", "--quiet");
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
    const { suites, ...chosen } = outputs(env);
    assert.deepEqual({ suites, ...chosen }, { suites: "", ...expected });
  });
}
