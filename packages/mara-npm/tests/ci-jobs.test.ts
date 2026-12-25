// The jobs of CI (.github/workflows/ci.yml). Each architecture's required check waits for every
// job of that architecture, so that a new job cannot be left out of it, and the jobs that share a
// set of tests cover every part of it once.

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

  test(`the suites of ${os} are the four of checks.yml, and each split covers its parts once`, () => {
    const suites = names.map((name) => field(jobs.get(name)!, "suite"));
    assert.deepEqual(suites.toSorted(), ["hosts", "native", "release", "units"]);
    for (const name of names) {
      const block = jobs.get(name)!;
      if (!["hosts", "native"].includes(field(block, "suite")!)) {
        assert.ok(!block.includes("matrix:"), `${name} runs once`);
        continue;
      }
      // Each entry is one part, and the count of entries is the number of parts. An entry that
      // repeats or is missing would leave a part of the tests out.
      const entries = block.match(/^ +shard: \[(.*)\]$/m)?.[1].split(", ").map(Number);
      assert.ok(entries, `${name} has a matrix of shards`);
      assert.deepEqual(
        entries,
        entries.map((_, index) => index + 1),
      );
      assert.ok(block.includes("shard: ${{ matrix.shard }}\n"), `${name} passes its shard`);
      assert.ok(block.includes("shards: ${{ strategy.job-total }}\n"), `${name} passes the count`);
    }
  });
}
