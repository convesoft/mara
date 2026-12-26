// .github/scripts/release-find-dry-run.sh with the real gh against the GitHub stub.

import assert from "node:assert/strict";
import { type TestContext, test } from "vitest";
import {
  type GitHub,
  type WorkflowRun,
  environment,
  outputs,
  run,
  startGitHub,
  temporaryDirectory,
} from "./support.ts";

const sha = "a".repeat(40);
const url = (id: number) => `http://github.localhost/o/r/actions/runs/${id}`;
const names = ["npm-dispatcher", "npm-ubuntu-22.04", "npm-ubuntu-22.04-arm"];

function dryRun(id: number, changes: Partial<WorkflowRun> = {}): WorkflowRun {
  return {
    id,
    html_url: url(id),
    head_sha: sha,
    head_branch: "main",
    event: "workflow_dispatch",
    status: "completed",
    conclusion: "success",
    jobs: jobs("success", "skipped"),
    // GitHub lists the newest first.
    artifacts: names
      .map((name, index) => ({ id: id * 10 + index, name, expired: false }))
      .reverse(),
    ...changes,
  };
}

function jobs(dry: string, publish: string) {
  return [
    { name: "Prepare", conclusion: "success" },
    { name: "Pack dispatcher", conclusion: "success" },
    { name: "Build (ubuntu-22.04)", conclusion: "success" },
    { name: "Build (ubuntu-22.04-arm)", conclusion: "success" },
    { name: "Verify install (ubuntu-22.04)", conclusion: "success" },
    { name: "Verify install (ubuntu-22.04-arm)", conclusion: "success" },
    { name: "Dry run", conclusion: dry },
    { name: "Publish", conclusion: publish },
    { name: "Registry check (${{ matrix.os }})", conclusion: publish },
    { name: "Tag", conclusion: publish },
  ];
}

async function find(t: TestContext, setUp: (github: GitHub) => void) {
  const directory = temporaryDirectory(t);
  const github = await startGitHub(t);
  setUp(github);
  const env = environment(directory, { ...github.env, SHA: sha });
  const result = await run("release-find-dry-run.sh", [], { cwd: directory, env });
  return { result, outputs: outputs(env) };
}

const none = { dry_run_id: "", dry_run_artifacts: "" };

test("a live run reuses the newest dry run on its commit and prints its link", async (t) => {
  // The first of the list, as GitHub sends it, then neither the first nor the last, so that its
  // place does not choose it.
  for (const [newest, ids] of [
    [8, [8, 7]],
    [9, [7, 9, 8]],
  ] as const) {
    const { result, outputs: found } = await find(t, (github) => {
      for (const id of ids) {
        github.run("release.yml", dryRun(id));
      }
    });
    assert.equal(result.status, 0, result.output);
    assert.deepEqual(found, {
      dry_run_id: `${newest}`,
      dry_run_artifacts: `${newest}0,${newest}1,${newest}2`,
    });
    assert.ok(
      result.stdout.includes(`the dry run ${url(newest)} built and verified`),
      result.output,
    );
  }
});

for (const [label, change] of [
  ["another commit", { head_sha: "b".repeat(40) }],
  ["another branch", { head_branch: "work" }],
  ["another event", { event: "push" }],
  ["a failed run", { conclusion: "failure" }],
  ["a cancelled run", { conclusion: "cancelled" }],
  ["a run that is not over", { status: "in_progress", conclusion: null }],
  ["an earlier full live run", { jobs: jobs("success", "success") }],
  ["an earlier live run that reused a dry run", { jobs: jobs("skipped", "success") }],
  [
    "a run without a Dry run job",
    { jobs: jobs("success", "skipped").filter((job) => job.name !== "Dry run") },
  ],
  ["missing artifacts", { artifacts: [] }],
  ["one missing artifact", { artifacts: dryRun(7).artifacts.slice(1) }],
  [
    "one expired artifact",
    { artifacts: dryRun(7).artifacts.map((entry, index) => ({ ...entry, expired: index === 0 })) },
  ],
] as [string, Partial<WorkflowRun>][]) {
  test(`with ${label} alone, the live run is a full run`, async (t) => {
    const { result, outputs: found } = await find(t, (github) =>
      github.run("release.yml", dryRun(7, change)),
    );
    assert.equal(result.status, 0, result.output);
    assert.deepEqual(found, none);
    assert.match(
      result.stdout,
      /^::notice title=Full run::No dry run on main has packages for a+ /m,
    );
  });
}

test("a run of another workflow is not a dry run", async (t) => {
  const { result, outputs: found } = await find(t, (github) => github.run("ci.yml", dryRun(7)));
  assert.equal(result.status, 0, result.output);
  assert.deepEqual(found, none);
});

test("a newer run that does not qualify leaves an older dry run in place", async (t) => {
  const { result, outputs: found } = await find(t, (github) => {
    github.run("release.yml", dryRun(9, { conclusion: "failure" }));
    github.run("release.yml", dryRun(8, { artifacts: [] }));
    github.run("release.yml", dryRun(7));
  });
  assert.equal(result.status, 0, result.output);
  assert.equal(found.dry_run_id, "7");
  assert.ok(result.stdout.includes(`the dry run ${url(8)} no longer has all of its packages`));
});

test("of two artifacts of one name, the one with the highest ID is taken", async (t) => {
  const again = (id: number) => ({ id, name: "npm-ubuntu-22.04", expired: false });
  // Of two, then of three, where the highest ID is neither the first nor the last.
  for (const others of [[again(99)], [again(99), again(50)]]) {
    const { result, outputs: found } = await find(t, (github) =>
      github.run("release.yml", dryRun(7, { artifacts: [...dryRun(7).artifacts, ...others] })),
    );
    assert.equal(result.status, 0, result.output);
    assert.equal(found.dry_run_artifacts, "70,99,72");
  }
});

for (const path of ["workflows/release.yml/runs", "runs/7/jobs", "runs/7/artifacts"]) {
  for (const [label, answer] of [
    ["a server error", { status: 500, body: { message: "stubbed" } }],
    ["no access", { status: 403, body: { message: "Resource not accessible by integration" } }],
    ["not found", { status: 404, body: { message: "Not Found" } }],
    ["another document", { status: 200, body: {} }],
    ["an empty body", { status: 200, body: "" }],
  ] as const) {
    test(`${label} for ${path} stops the run and never reads as absence`, async (t) => {
      const { result, outputs: found } = await find(t, (github) => {
        github.run("release.yml", dryRun(7));
        github.failActions(path, answer);
      });
      assert.notEqual(result.status, 0, result.output);
      assert.match(result.stderr, /::error::GitHub gave no usable answer for actions\//);
      assert.deepEqual(found, {});
    });
  }
}
