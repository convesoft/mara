// The jobs of CI (.github/workflows/ci.yml). Each architecture's required check waits for every
// job of that architecture by name, so that a new job cannot be left out of it. The Hosts jobs and
// the Native jobs each cover every part of their tests once, and together every test of the debug
// build except the performance tests that the Release job runs from the optimized build. Each other
// check of a full run has one job.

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
    // The steps after it compare the tests that the jobs report (performance-tests.test.ts).
    assert.equal(
      gate.slice(gate.indexOf("      - uses:")).trimEnd(),
      `      - uses: actions/checkout@v7
        with:
          sparse-checkout: .github/scripts
      - name: Require one job for each performance test
        env:
          NEEDS: \${{ toJSON(needs) }}
        run: node .github/scripts/performance-tests.mjs compare`,
    );
    assert.equal(gate.match(/^ {6}- /gm)?.length, 3, "the check has these three steps");
    assert.equal(gate.match(/\bif:/g)?.length, 1, "no step has a condition");
    assert.doesNotMatch(gate, /continue-on-error/);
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
function named(name: string) {
  const start = checksWorkflow.indexOf(`      - name: ${name}\n`);
  assert.notEqual(start, -1, `checks.yml has no step ${name}`);
  return checksWorkflow.slice(start, checksWorkflow.indexOf("\n      - ", start + 1));
}
// A step that runs one part of its tests. It reads the part from the inputs of its job.
function step(name: string) {
  const block = named(name);
  assert.equal(field(block, 10, "SHARD"), "${{ inputs.shard }}");
  assert.equal(field(block, 10, "SHARDS"), "${{ inputs.shards }}");
  return block;
}
// The lines of a step's script that run, so without its comments and empty lines.
const commands = (script: string) =>
  script.split("\n").filter((line) => line.trim() !== "" && !line.trim().startsWith("#"));
const script = (block: string) => block.split("        run: |\n")[1];
const hostsStep = "Hosts, other crates and project validation";
// The part of the Hosts step that runs only on a full run.
const full = () =>
  step(hostsStep).match(
    /^ {10}if \[\[ "\$SCOPE" == full \]\]; then\n((?: {12}.*\n)+) {10}fi\n/m,
  )?.[1] ?? assert.fail("the Hosts step has no part for a full run");
// The command of the Hosts jobs for the binaries in the default filter of the profile. Hosts builds
// only the binaries that its command names, so the command names each of the filter.
function hostsTests() {
  const profile = fs
    .readFileSync(path.join(root, ".config", "nextest.toml"), "utf8")
    .match(/^\[profile\.ci-functional\]\ndefault-filter = '(.+)'$/m)?.[1];
  assert.ok(profile, "the profile ci-functional has a default filter");
  const binaries = profile.split(" | ").map((term) => {
    const name = term.match(/^binary_id\(=mara::(\w+)\)$/)?.[1];
    assert.ok(name, `${term} names one integration binary of mara`);
    return `--test ${name}`;
  });
  return `            cargo nextest run --locked --workspace --profile ci-functional ${binaries.join(" ")} --partition "count:$SHARD/$SHARDS" || hosts=$?`;
}

// The last lines of a step that runs performance tests: list them with the arguments of the run.
const reported = [
  '          cargo nextest list "${tests[@]}" --message-format json > "$RUNNER_TEMP/tests.json"',
  '          node .github/scripts/performance-tests.mjs report "$RUNNER_TEMP/tests.json" >> "$GITHUB_OUTPUT"',
];

test("the Hosts jobs share the binaries of the default filter and the Native jobs run the others", () => {
  assert.deepEqual(full().match(/^ *cargo nextest run .*$/gm), [hostsTests()]);
  // The whole script, so that no line ends it before the tests.
  assert.deepEqual(commands(script(step("Native tests"))), [
    "          pnpm nx run cargo-workspace:souffle --output-style=static",
    "          tests=(",
    "            --locked --workspace --profile ci-functional --ignore-default-filter",
    "            -E 'not default() & not (binary_id(=mara::performance) & not test(/^(warm|warm_code)::/))'",
    '            --partition "hash:$SHARD/$SHARDS"',
    "          )",
    '          cargo nextest run "${tests[@]}"',
    "          if (( SHARD == 1 )); then cargo test --locked --workspace --doc; fi",
    ...reported,
  ]);
});

test("the Release job runs the optimized performance tests, and every job reports what it ran", () => {
  const optimized = named("Check optimized behavior and deterministic work counts");
  assert.equal(
    field(optimized, 8, "if"),
    "inputs.suite == 'release' && steps.scope.outputs.release == 'true'",
  );
  // Only the required check of a full run reads the report.
  assert.equal(field(optimized, 10, "SCOPE"), "${{ steps.scope.outputs.scope }}");
  assert.deepEqual(commands(script(optimized)), [
    "          pnpm nx run cargo-workspace:souffle --output-style=static",
    "          tests=(--locked --release --package mara --test performance --profile ci)",
    '          cargo nextest run "${tests[@]}"',
    '          if [[ "$SCOPE" == full ]]; then',
    ...reported.map((line) => `  ${line}`),
    "          fi",
  ]);
  assert.equal(field(optimized, 8, "id"), "optimized");
  assert.equal(field(named("Native tests"), 8, "id"), "native");
  // The outputs of the job, which the workflow hands on to the required check.
  assert.ok(
    checksWorkflow.includes(`    outputs:
      scope: \${{ steps.scope.outputs.scope }}
      performance: \${{ steps.native.outputs.performance || steps.optimized.outputs.performance }}
`),
  );
  for (const name of ["scope", "performance"])
    assert.ok(checksWorkflow.includes(`        value: \${{ jobs.run.outputs.${name} }}\n`));
  // The check reads which jobs owe a report from the suite that each was started with.
  assert.ok(checksWorkflow.includes("        value: ${{ inputs.suite }}\n"));
});

test("a full run reaches the tests of every Hosts job, and one job has each check that is not split", () => {
  const hosts = script(step(hostsStep));
  // Every line before the part of a full run. Only the first job validates, and nothing but a
  // run that only validates ends the script here.
  assert.deepEqual(
    commands(hosts.slice(0, hosts.indexOf('          if [[ "$SCOPE" == full ]]; then\n'))),
    [
      "          if (( SHARD == 1 )); then",
      "            pnpm nx run-many -t validate zban-check --skip-nx-cache --output-style=static",
      "          fi",
      '          if [[ "$SCOPE" == validate ]]; then exit 0; fi',
    ],
  );
  assert.equal(checksWorkflow.match(/ validate zban-check /g)?.length, 1);
  // Every line of that part. Each job builds what its tests install, native Soufflé included,
  // which only the first job has from the validation. The last job runs the npm tests beside its
  // own, and the step fails when either of the two fails.
  assert.deepEqual(commands(full()), [
    "            pnpm nx run-many -t build -p mara-browser mara-node --output-style=static",
    "            pnpm nx run cargo-workspace:souffle --output-style=static",
    "            npm=",
    "            if (( SHARD == SHARDS )); then",
    "              pnpm nx run-many -t test -p mara-npm --skip-nx-cache --output-style=static &",
    "              npm=$!",
    "            fi",
    "            hosts=0",
    hostsTests(),
    '            if [[ -n "$npm" ]]; then wait "$npm"; fi',
    '            exit "$hosts"',
  ]);
  assert.equal(checksWorkflow.match(/ -p mara-npm /g)?.length, 1);
  assert.equal(checksWorkflow.match(/cargo test .*--doc/g)?.length, 1);
});

// The commands above run only where the condition of their step holds. One that names a shard
// would leave out the tests of that part, or the validation of the runs that are not full.
test("the steps of a full run have work in every job of their suite", () => {
  const decide = named("Decide whether this Hosts job has work");
  assert.equal(field(decide, 8, "id"), "job");
  assert.equal(
    field(decide, 8, "if"),
    "inputs.suite == 'hosts' && (inputs.shard == 1 || steps.scope.outputs.scope == 'full')",
  );
  assert.equal(field(decide, 8, "run"), 'echo "hosts=true" >> "$GITHUB_OUTPUT"');
  assert.equal(field(step(hostsStep), 8, "if"), "steps.job.outputs.hosts == 'true'");
  assert.equal(
    field(step("Native tests"), 8, "if"),
    "inputs.suite == 'native' && steps.scope.outputs.scope == 'full'",
  );
});
