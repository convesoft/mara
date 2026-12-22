import assert from "node:assert/strict";
import { test, vi } from "vitest";
import { updateNext } from "../../../.github/scripts/update-branches.mjs";

const repo = "convesoft/mara";
const actor = 42;
const pr = {
  state: "open",
  number: 12,
  mergeable: true,
  draft: false,
  base: { ref: "main" },
  head: { repo: { full_name: repo }, sha: "abc" },
  auto_merge: { merge_method: "squash", enabled_by: { id: actor } },
};

const list = "pulls?state=open&base=main&sort=created&direction=asc&per_page=100&page=";
const first = list + 1;
const compare = "compare/main...abc?per_page=1";

function run(responses: Record<string, unknown>, dryRun = false) {
  const updates: unknown[] = [];
  async function request(path: string, body?: unknown) {
    if (body) updates.push({ path, body });
    else assert.ok(Object.hasOwn(responses, path), `Unexpected read of ${path}`);
    return responses[path];
  }
  return { updates, result: updateNext(request, repo, actor, dryRun) };
}

test("ignore drafts, other repositories, non-main bases and missing or unauthorized opt-ins", async () => {
  const skipped = [
    { ...pr, auto_merge: null },
    { ...pr, draft: true },
    { ...pr, base: { ref: "release" } },
    { ...pr, head: { repo: { full_name: "fork/mara" } } },
    { ...pr, auto_merge: { ...pr.auto_merge, enabled_by: { id: 43 } } },
    { ...pr, auto_merge: { ...pr.auto_merge, merge_method: "rebase" } },
  ];
  const { updates, result } = run({ [first]: skipped });
  assert.match(await result, /No eligible/);
  assert.deepEqual(updates, []);
});

test("only the oldest eligible PR gets a conditional branch update", async () => {
  const { updates, result } = run({
    [first]: Array(100).fill({ ...pr, auto_merge: null }),
    [list + 2]: [pr, { ...pr, number: 13 }],
    [compare]: { behind_by: 2 },
    "pulls/12": pr,
  });
  await result;
  assert.deepEqual(updates, [
    { path: "pulls/12/update-branch", body: { expected_head_sha: "abc" } },
  ]);
});

test("an up-to-date PR waits for CI without updating another PR", async () => {
  const { updates, result } = run({
    [first]: [pr, { ...pr, number: 13 }],
    [compare]: { behind_by: 0 },
  });
  assert.match(await result, /already includes main/);
  assert.deepEqual(updates, []);
});

test("manual dispatch verifies selection without writing", async () => {
  const { updates, result } = run(
    { [first]: [pr], [compare]: { behind_by: 3 }, "pulls/12": pr },
    true,
  );
  assert.match(await result, /Would update #12/);
  assert.deepEqual(updates, []);
});

test("unknown mergeability stops the update after bounded retries", async () => {
  vi.useFakeTimers();
  try {
    const { updates, result } = run({
      [first]: [pr],
      [compare]: { behind_by: 1 },
      "pulls/12": { ...pr, mergeable: null },
    });
    const rejection = assert.rejects(result, /Mergeability unknown/);
    await vi.advanceTimersByTimeAsync(6000);
    await rejection;
    assert.deepEqual(updates, []);
  } finally {
    vi.useRealTimers();
  }
});

test("cancelled auto-merge, conflicts and concurrent edits stop the refresh", async () => {
  for (const live of [
    { ...pr, auto_merge: null },
    { ...pr, head: { ...pr.head, sha: "def" } },
    { ...pr, mergeable: false },
  ]) {
    const { updates, result } = run({
      [first]: [pr],
      [compare]: { behind_by: 1 },
      "pulls/12": live,
    });
    await assert.rejects(result, /changed|conflicts/);
    assert.deepEqual(updates, []);
  }
});
