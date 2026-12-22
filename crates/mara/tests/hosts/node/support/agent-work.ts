// Compare each document operation across hosts. The CLI and daemon tests cover the
// individual diagnostic variants. Keep a client refusal, a server error, failed writes,
// pagination, a broken project and program faults here.

import assert from "node:assert/strict";

import type { Json } from "./hosts.ts";
import type { Lockstep } from "./lockstep.ts";

/** An invariant over code links, so that an item validation reads code. */
const IMPLEMENTED =
  '\n[invariants.requirement-implemented]\nprogram = ".mara/rules/readiness.dl"\n' +
  'relation = "not_implemented"\nseverity = "warning"\n' +
  'message = "No code implements this requirement"\n';

export async function agentWork(s: Lockstep) {
  await s.write(".mara/config.toml", s.read(".mara/config.toml") + IMPLEMENTED);
  await s.run("item_create", {
    type: "need",
    path: "docs/agent/needs.mara.md",
    title: "Fast answers",
    field: ["status=draft"],
    body: "Agents get answers quickly.",
  });
  const inputs = { candidate: "abc", verification_result: [] };

  await s.run("project_validate");
  await s.run("schema_list");
  await s.run("schema_get", { name: "requirement" });
  await s.run("schema_validate");
  await s.write("docs/agent/reqs.mara.md", "# Requirements\n\nPerformance obligations.\n");
  await s.run("item_create", {
    type: "requirement",
    path: "docs/agent/reqs.mara.md",
    title: "Cold read time",
    field: ["status=draft"],
    body: "A cold read takes at most 200 ms.",
  });
  await s.run("item_create", {
    type: "requirement",
    path: "docs/agent/reqs.mara.md",
    id: "REQ-WARM-READ",
    title: "Warm read time",
    field: ["status=draft"],
    body: "A warm read takes at most 20 ms.",
    line: 3,
  });
  await s.run("relation_add", {
    source: "REQ-COLD-READ-TIME",
    relation: "satisfies",
    target: "NEED-FAST-ANSWERS",
  });
  await s.run("relation_add", {
    source: "NEED-FAST-ANSWERS",
    relation: "satisfied_by",
    target: "REQ-WARM-READ",
  });

  await s.write(
    "src/agent/read.rs",
    "// @mara implements REQ-COLD-READ-TIME\npub fn cold() {\n    warm(); // @mara implements REQ-WARM-READ\n}\n",
  );
  await s.write("src/agent/typo.rs", "// @mara implements REQ-COLD-READ\nfn typo() {}\n");
  await s.run("project_validate");
  await s.run("relation_list", { node: "REQ-COLD-READ-TIME" });
  await s.run("relation_list", { node: "REQ-WARM-READ", relation: ["implemented_by"] });
  await s.run("relation_list", { node: "src/agent/read.rs:3" });
  await s.run("get", { node: "src/agent/read.rs:2" });
  await s.run("query_execute", { name: "implemented" });
  await s.run("query_view", {
    name: "requirement-verification",
    input: inputs,
  });
  await s.run("item_delete", { item: "REQ-WARM-READ" });
  await s.write("src/agent/typo.rs", "// @mara implements REQ-COLD-READ-TIME\nfn typo() {}\n");
  await s.run("item_update", {
    item: "REQ-COLD-READ-TIME",
    title: "Cold read budget",
    body: "A cold read takes at most 200 ms at 16×.",
  });
  await s.run("get", { node: "REQ-COLD-READ-TIME" });
  await s.run("get", { node: "docs/agent/reqs.mara.md" });
  await s.run("search", { query: "cold read", limit: 5 });
  await s.run("item_list", { field: ["status=draft"], path: ["docs/agent"] });
  const page = await s.run("item_list", { limit: 1 });
  await s.run("item_list", { limit: 1, cursor: page.next_cursor });
  await s.run("item_move", { "id-or-mid": "REQ-COLD-READ-TIME", path: "docs/agent/perf/reqs.mara.md" });
  await s.run("item_move", { "id-or-mid": "REQ-WARM-READ", path: "docs/agent/reqs.mara.md", line: 1 });
  await s.run("item_rename", { "id-or-mid": "REQ-COLD-READ-TIME", "new-id": "REQ-COLD-READ-BUDGET" });
  await s.run("relation_list", { node: "src/agent/read.rs:1" });
  await s.run("item_rename", { "id-or-mid": "REQ-COLD-READ-BUDGET", "new-id": "NEED-WRONG" });

  // Hand edits: a document moved by hand, and an item written without an anchor whose relation
  // names its target by ID.
  await s.rename("docs/agent/needs.mara.md", "docs/agent/product/needs.mara.md");
  await s.write(
    "docs/agent/hand.mara.md",
    "# Hand notes\n\n---\n\n## Hand written\n\n| Type | Requirement |\n| --- | --- |\n" +
      "| ID | REQ-HAND-WRITTEN |\n| Status | Draft |\n| Satisfies | NEED-FAST-ANSWERS |\n\n" +
      "Written without an anchor.\n",
  );
  await s.run("project_validate");
  await s.run("project_fix");
  await s.run("project_validate", { path: ["docs/agent"], limit: 10 });
  await s.run("item_validate", { "id-or-mid": "REQ-HAND-WRITTEN" });
  await s.run("query_gate", { name: "verified", id: ["REQ-HAND-WRITTEN"], input: inputs });
  await s.run("query_report", {
    name: "verified",
    id: "REQ-HAND-WRITTEN",
    input: inputs,
    complete: ["verification_result"],
  });

  await s.run("get", { node: "REQ-NOPE" });
  await s.run("item_list", { limit: 0 }, { rejected: true });
  await s.run("query_gate", { name: "verified", id: [] }, { rejected: true });
  const relation = { source: "REQ-HAND-WRITTEN", relation: "satisfies", target: "NEED-FAST-ANSWERS" };
  await s.run("relation_remove", relation);
  await s.run("item_delete", { item: "REQ-HAND-WRITTEN" });

  await s.run("query_list");
  // Check integer row transport and a bad cell without duplicating the template gates.
  await s.write(".mara/config.toml", s.read(".mara/config.toml") +
    '\n[queries.numbers]\nprogram = ".mara/rules/numbers.dl"\nrelation = "seen"\n' +
    'description = "Supplied numbers"\ninputs = ["supplied"]\n');
  await s.write(".mara/rules/numbers.dl",
    '.include "mara.dl"\n.decl supplied(n: number)\n.decl seen(m: Mid, n: number)\nseen(m, n) :- item(m, _, "REQ-COLD-READ-BUDGET", _, _, _), supplied(n).\n');
  const numbers = (value: number) => s.run("query_execute", { name: "numbers", input: { supplied: [[value]] } });
  const result = await numbers(-2_147_483_648);
  assert.deepEqual(result.rows?.map((row: Json) => row.values[1]), [-2_147_483_648], JSON.stringify(result));
  const invalid = await numbers(1.5);
  assert.equal(invalid.error?.code, "invalid-input", JSON.stringify(invalid));
  // An error in the program of an existing gate must also reach the client.
  await s.write(".mara/rules/readiness.dl", '.include "mara.dl"\n.decl bad(m: Mid)\nbad(m) :- missing(m).\n');
  await s.run("query_gate", { name: "verified", id: ["REQ-WARM-READ"], input: inputs });

  // Validation can still diagnose a broken schema.
  const schema = s.read(".mara/schema.toml");
  await s.write(".mara/schema.toml", "format_version = 1\nstatuses = [\n");
  await s.run("item_list");
  await s.run("project_fix");
  await s.run("project_validate");
  await s.run("schema_validate");
  await s.write(".mara/schema.toml", schema);
}
