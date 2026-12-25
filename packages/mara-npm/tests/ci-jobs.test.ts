// The jobs of CI (.github/workflows/ci.yml). Each architecture's required check waits for every
// job of that architecture by name, so that a new job cannot be left out of it. The Hosts jobs and
// the Native jobs each cover every part of their tests once, and together every test of the debug
// build. Each other check of a full run has one job.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { root } from "../scripts/packages.mjs";

const read = (name: string) =>
  fs.readFileSync(path.join(root, ".github", "workflows", name), "utf8");
const workflow = read("ci.yml");
// The jobs of each suite that a full run starts on one architecture.
const layout = { hosts: 2, native: 4, release: 1 };

// The jobs of the workflow, each with the text of its block.
const jobs = new Map(
  [
    ...workflow
      .slice(workflow.indexOf("\njobs:\n"))
      .matchAll(/^ {2}([\w-]+):\n((?: {4}.*\n|\n)*)/gm),
  ].map((match) => [match[1], match[2]] as const),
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
    const needs = field(gate, 4, "needs")
      ?.replace(/^\[|\]$/g, "")
      .split(", ");
    assert.deepEqual(needs?.toSorted(), names.toSorted());
    // Without this condition on the job, a failed job skips the check, and a skipped check is
    // not a failure.
    assert.equal(field(gate, 4, "if"), "always()");
    assert.equal(field(gate, 10, "RESULTS"), "${{ join(needs.*.result, ' ') }}");
    assert.equal(
      field(gate, 8, "run"),
      `test "$RESULTS" = '${names.map(() => "success").join(" ")}'`,
    );
    assert.equal(gate.match(/^ {6}- /gm)?.length, 1, "the check has this one step");
  });

  test(`${os} runs every part of Hosts and Native once and Release, each as a job of its own`, () => {
    const blocks = names.map((name) => jobs.get(name)!);
    // A matrix reports one result for all its jobs, so the required check could not tell them apart.
    for (const block of blocks) assert.ok(!block.includes("matrix:"));
    assert.equal(blocks.length, 7);
    for (const [suite, count] of Object.entries(layout)) {
      const parts = blocks.filter((block) => input(block, "suite") === suite);
      assert.equal(parts.length, count, `jobs of ${suite}`);
      // Each job runs one part of `shards`. A part that repeats or is missing would leave tests
      // out. Both inputs default to 1.
      assert.deepEqual(
        parts.map((block) => Number(input(block, "shard") ?? 1)).toSorted(),
        parts.map((_, index) => index + 1),
        `parts of ${suite}`,
      );
      for (const block of parts) assert.equal(Number(input(block, "shards") ?? 1), count);
    }
  });
}

const checksWorkflow = read("checks.yml");
// The text of one step of checks.yml, from its name to the next step.
function step(name: string) {
  const start = checksWorkflow.indexOf(`      - name: ${name}\n`);
  assert.notEqual(start, -1, `checks.yml has no step ${name}`);
  const block = checksWorkflow.slice(start, checksWorkflow.indexOf("\n      - ", start + 1));
  assert.equal(field(block, 10, "SHARD"), "${{ inputs.shard }}");
  assert.equal(field(block, 10, "SHARDS"), "${{ inputs.shards }}");
  return block;
}
// The part of the Hosts step that runs only on a full run.
const full = () =>
  step("Hosts, other crates and project validation").match(
    /^ {10}if \[\[ "\$SCOPE" == full \]\]; then\n((?: {12}.*\n)+) {10}fi\n/m,
  )?.[1] ?? assert.fail("the Hosts step has no part for a full run");

test("the Hosts jobs share the binaries of the default filter and the Native jobs run the others", () => {
  const profile = fs
    .readFileSync(path.join(root, ".config", "nextest.toml"), "utf8")
    .match(/^\[profile\.ci-functional\]\ndefault-filter = '(.+)'$/m)?.[1];
  assert.ok(profile, "the profile ci-functional has a default filter");
  // Hosts builds only the binaries that its command names, so the command names each of the filter.
  const binaries = profile.split(" | ").map((term) => {
    const name = term.match(/^binary_id\(=mara::(\w+)\)$/)?.[1];
    assert.ok(name, `${term} names one integration binary of mara`);
    return `--test ${name}`;
  });
  const hosts = full().match(/^ *cargo nextest run .*$/gm);
  assert.deepEqual(hosts, [
    `            cargo nextest run --locked --workspace --profile ci-functional ${binaries.join(" ")} --partition "count:$SHARD/$SHARDS" || hosts=$?`,
  ]);

  const native = step("Native tests").match(/^ *cargo nextest run .*$/gm);
  assert.deepEqual(native, [
    `          cargo nextest run --locked --workspace --profile ci-functional --ignore-default-filter -E 'not default()' --partition "hash:$SHARD/$SHARDS"`,
  ]);
});

test("one job of a full run has each check that is not split", () => {
  const hosts = step("Hosts, other crates and project validation");
  assert.ok(
    hosts.includes(
      "          if (( SHARD == 1 )); then\n" +
        "            pnpm nx run-many -t validate zban-check --skip-nx-cache --output-style=static\n" +
        "          fi\n",
    ),
  );
  assert.equal(checksWorkflow.match(/ validate zban-check /g)?.length, 1);
  assert.ok(
    full().includes(
      "            if (( SHARD == SHARDS )); then\n" +
        "              pnpm nx run-many -t test -p mara-npm --skip-nx-cache --output-style=static &\n" +
        "              npm=$!\n" +
        "            fi\n",
    ),
  );
  // The step fails when either the npm tests or the tests of the hosts fail.
  assert.ok(
    full().endsWith(
      '            if [[ -n "$npm" ]]; then wait "$npm"; fi\n            exit "$hosts"\n',
    ),
  );
  assert.equal(checksWorkflow.match(/ -p mara-npm /g)?.length, 1);
  assert.ok(
    step("Native tests").includes(
      "          if (( SHARD == 1 )); then cargo test --locked --workspace --doc; fi\n",
    ),
  );
  assert.equal(checksWorkflow.match(/cargo test .*--doc/g)?.length, 1);
});
