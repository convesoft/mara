// The jobs of CI (.github/workflows/ci.yml). Each architecture's required check waits for every
// job of that architecture by name, so that a new job cannot be left out of it, and the native
// shards cover every part of their tests once.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { root } from "../scripts/packages.mjs";

const workflow = fs.readFileSync(path.join(root, ".github", "workflows", "ci.yml"), "utf8");

// The jobs of the workflow, each with the text of its block.
const jobs = new Map(
  [...workflow.slice(workflow.indexOf("\njobs:\n")).matchAll(/^ {2}([\w-]+):\n((?: {4}.*\n|\n)*)/gm)].map(
    (match) => [match[1], match[2]] as const,
  ),
);
const field = (block: string, name: string) =>
  block.match(new RegExp(`^ +${name}: (.+)$`, "m"))?.[1];
// The jobs that run checks.yml, by the runner image they pass to it.
const checks = new Map<string, string[]>();
for (const [name, block] of jobs) {
  if (!block.includes("uses: ./.github/workflows/checks.yml")) continue;
  const os = field(block, "os");
  assert.ok(os, `the job ${name} names no runner image`);
  checks.set(os, [...(checks.get(os) ?? []), name]);
}

test("both Linux architectures run the checks", () => {
  assert.deepEqual([...checks.keys()].sort(), ["ubuntu-22.04", "ubuntu-22.04-arm"]);
});

for (const [os, names] of checks) {
  test(`the required check of ${os} passes only when each of its jobs succeeded`, () => {
    const gates = [...jobs].filter(([, block]) => field(block, "name") === `Checks (${os})`);
    assert.equal(gates.length, 1, `one job is named Checks (${os})`);
    const [, gate] = gates[0];
    const needs = field(gate, "needs")?.replace(/^\[|\]$/g, "").split(", ");
    assert.deepEqual(needs?.toSorted(), names.toSorted());
    // Without this condition a failed job skips the check, and a skipped check is not a failure.
    assert.equal(field(gate, "if"), "always()");
    assert.equal(field(gate, "RESULTS"), "${{ join(needs.*.result, ' ') }}");
    assert.equal(field(gate, "run"), `test "$RESULTS" = '${names.map(() => "success").join(" ")}'`);
  });

  test(`${os} runs Hosts, Release and every Native shard once, each as a job of its own`, () => {
    const blocks = names.map((name) => jobs.get(name)!);
    // A matrix reports one result for all its jobs, so the required check could not tell them apart.
    for (const block of blocks) assert.ok(!block.includes("matrix:"));
    const native = blocks.filter((block) => field(block, "suite") === "native");
    assert.ok(native.length > 0, "a job runs the native tests");
    assert.deepEqual(
      blocks.map((block) => field(block, "suite")).toSorted(),
      ["hosts", ...native.map(() => "native"), "release"],
    );
    // Each job runs one part of `shards`. A part that repeats or is missing would leave tests out.
    assert.deepEqual(
      native.map((block) => Number(field(block, "shard"))).toSorted(),
      native.map((_, index) => index + 1),
    );
    for (const block of native) assert.equal(field(block, "shards"), String(native.length));
  });
}
