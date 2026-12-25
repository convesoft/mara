// The jobs of CI (.github/workflows/ci.yml). Each architecture's required check waits for every
// job of that architecture by name, so that a new job cannot be left out of it, and the native
// shards cover every part of their tests once.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { root } from "../scripts/packages.mjs";

const read = (name: string) => fs.readFileSync(path.join(root, ".github", "workflows", name), "utf8");
const workflow = read("ci.yml");

// The jobs of the workflow, each with the text of its block.
const jobs = new Map(
  [...workflow.slice(workflow.indexOf("\njobs:\n")).matchAll(/^ {2}([\w-]+):\n((?: {4}.*\n|\n)*)/gm)].map(
    (match) => [match[1], match[2]] as const,
  ),
);
// The value of a key at one depth of a job's block: 4 spaces for the job's own keys, 6 for the
// inputs under `with`, 8 for a step's keys and 10 for a step's variables. A key at another depth,
// such as an `if` of a step, is another key.
const field = (block: string, indent: number, name: string) =>
  block.match(new RegExp(`^ {${indent}}(?:- )?${name}: (.+)$`, "m"))?.[1];
const input = (block: string, name: string) => field(block, 6, name);
// The jobs that run checks.yml, by the runner image they pass to it.
const checks = new Map<string, string[]>();
for (const [name, block] of jobs) {
  if (field(block, 4, "uses") !== "./.github/workflows/checks.yml") continue;
  const os = input(block, "os");
  assert.ok(os, `the job ${name} names no runner image`);
  checks.set(os, [...(checks.get(os) ?? []), name]);
}

test("both Linux architectures run the checks", () => {
  assert.deepEqual([...checks.keys()].sort(), ["ubuntu-22.04", "ubuntu-22.04-arm"]);
});

for (const [os, names] of checks) {
  test(`the required check of ${os} passes only when each of its jobs succeeded`, () => {
    const gates = [...jobs].filter(([, block]) => field(block, 4, "name") === `Checks (${os})`);
    assert.equal(gates.length, 1, `one job is named Checks (${os})`);
    const [, gate] = gates[0];
    const needs = field(gate, 4, "needs")?.replace(/^\[|\]$/g, "").split(", ");
    assert.deepEqual(needs?.toSorted(), names.toSorted());
    // Without this condition on the job, a failed job skips the check, and a skipped check is
    // not a failure.
    assert.equal(field(gate, 4, "if"), "always()");
    assert.equal(field(gate, 10, "RESULTS"), "${{ join(needs.*.result, ' ') }}");
    assert.equal(field(gate, 8, "run"), `test "$RESULTS" = '${names.map(() => "success").join(" ")}'`);
    assert.equal(gate.match(/^ {6}- /gm)?.length, 1, "the check has this one step");
  });

  test(`${os} runs Hosts, Release and every Native shard once, each as a job of its own`, () => {
    const blocks = names.map((name) => jobs.get(name)!);
    // A matrix reports one result for all its jobs, so the required check could not tell them apart.
    for (const block of blocks) assert.ok(!block.includes("matrix:"));
    const native = blocks.filter((block) => input(block, "suite") === "native");
    assert.ok(native.length > 0, "a job runs the native tests");
    assert.deepEqual(
      blocks.map((block) => input(block, "suite")).toSorted(),
      ["hosts", ...native.map(() => "native"), "release"],
    );
    // Each job runs one part of `shards`. A part that repeats or is missing would leave tests out.
    assert.deepEqual(
      native.map((block) => Number(input(block, "shard"))).toSorted(),
      native.map((_, index) => index + 1),
    );
    for (const block of native) assert.equal(input(block, "shards"), String(native.length));
  });
}

test("the native tests run the part that their job names", () => {
  const steps = read("checks.yml");
  const start = steps.indexOf("      - name: Native integration tests\n");
  assert.notEqual(start, -1);
  const step = steps.slice(start, steps.indexOf("\n      - ", start + 1));
  assert.equal(field(step, 10, "SHARD"), "${{ inputs.shard }}");
  assert.equal(field(step, 10, "SHARDS"), "${{ inputs.shards }}");
  const commands = step.match(/^ {10}cargo nextest run .*$/gm);
  assert.equal(commands?.length, 1, "the step runs one nextest command");
  assert.ok(commands[0].endsWith(` -E 'not default()' --partition "hash:$SHARD/$SHARDS"`));
});
