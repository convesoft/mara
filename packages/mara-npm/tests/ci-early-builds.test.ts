// The builds that checks.yml starts in the background. Each must be the build of a later command
// under the same condition. That command then waits for the build, so the build saves time and
// has ended before any step saves a cache. A build that no command waits for would only take
// cores from the steps beside it.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { root } from "../scripts/packages.mjs";

const workflow = fs.readFileSync(path.join(root, ".github", "workflows", "checks.yml"), "utf8");

// The text of one step, from its name to the next step.
function step(name: string) {
  const start = workflow.indexOf(`      - name: ${name}\n`);
  assert.notEqual(start, -1, `checks.yml has no step ${name}`);
  const end = workflow.indexOf("\n      - ", start + 1);
  return workflow.slice(start, end === -1 ? undefined : end);
}
const condition = (block: string) => block.match(/^ {8}if: (.+)$/m)?.[1];
// The command that a step leaves running when it ends.
function background(block: string) {
  const command = block.match(/^ {10}nohup (cargo .+)$/m)?.[1];
  assert.ok(command, "the step starts a cargo command with nohup");
  assert.match(block, /< \/dev\/null &\n?$/, "the step does not wait for the command");
  return command;
}

test("Release starts the optimized build of the command that runs the performance tests", () => {
  const early = step("Start the optimized build of the performance tests");
  const check = step("Check optimized behavior and deterministic work counts");
  assert.ok(workflow.indexOf(early) < workflow.indexOf(check));
  assert.equal(condition(early), condition(check));
  const command = background(early);
  assert.ok(command.endsWith(" --no-run"), "the early command builds and runs no test");
  assert.ok(check.includes(`          ${command.slice(0, -" --no-run".length)}\n`));
});

test("Each Hosts job starts the WebAssembly build only for the run in which it builds the hosts", () => {
  const early = step("Start the WebAssembly build of the browser package");
  const check = step("Hosts, other crates and project validation");
  assert.ok(workflow.indexOf(early) < workflow.indexOf(check));
  assert.equal(condition(check), "steps.job.outputs.hosts == 'true'");
  assert.equal(condition(early), `${condition(check)} && steps.scope.outputs.scope == 'full'`);
  const command = background(early);
  assert.equal(
    command,
    "cargo build --locked --release --target wasm32-unknown-unknown --package mara-wasm",
  );
  // Every Hosts job of a full run runs that same command before copying the module into
  // `packages/mara-browser`, unless an earlier check fails the job.
  const full =
    check.match(/^ {10}if \[\[ "\$SCOPE" == full \]\]; then\n((?: {12}.*\n)+) {10}fi\n/m)?.[1] ??
    assert.fail("the Hosts step has no part for a full run");
  assert.ok(full.includes(`            ${command}\n`));
});
