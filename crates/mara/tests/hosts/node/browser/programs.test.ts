// Compare browser fact rows, runs and arithmetic with CLI direct mode. The proofs are in
// `explanations.test.ts` and most faults in `faults.test.ts`: nextest runs the three side by side.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, test } from "vitest";

import { type Json, browserSuite, cliStats } from "../support/hosts.ts";
import { admitted, bothSeverities, declare } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

/** Copy each fact relation into one that starts with an item's MID. */
const FACTS = readFileSync(new URL("../../../support/facts.dl", import.meta.url), "utf8");

const FACT_RELATIONS = ["r_item", "r_title", "r_revision", "r_field", "r_edge", "r_folded", "r_complete", "r_note"];

/** The configuration of the fixture `facts` with a query on each relation of [`FACT_RELATIONS`]. */
function factsConfig() {
  let config =
    'format_version = 1\nschema = ".mara/schema.toml"\n\n[documents]\nformat_version = 1\n' +
    'include = ["**/*.mara.md"]\n\n[rules]\nprograms = [".mara/rules/*.dl"]\n';
  for (const relation of FACT_RELATIONS) {
    config +=
      `\n[queries.${relation}]\nprogram = ".mara/rules/facts.dl"\nrelation = "${relation}"\n` +
      `description = "The rows of ${relation}"\ninputs = ["note"]\n`;
  }
  return config;
}

const SCAN = `.include "mara.dl"
.decl r_hash(hash: symbol)
r_hash(h) :- scan_hash(h).
.decl r_input(kind: symbol, name: symbol, path: Path, value: symbol)
r_input(k, n, p, v) :- scan_input(k, n, p, v).
`;

const SCAN_ENTRIES = ["r_hash", "r_input"]
  .map((name) => `\n[queries.${name}]\nprogram = ".mara/rules/p.dl"\nrelation = "${name}"\ndescription = "d"\n`)
  .join("");

describe("programs in a browser workspace give the rows and proofs of CLI direct mode", { timeout: 600_000 }, () => {
  const suite = browserSuite({ souffle: true });

  test("each fact relation and a supplied input read back through a query", async () => {
    const workspace = await Compared.create(suite.page, "facts");
    await workspace.write(".mara/rules/facts.dl", FACTS);
    await workspace.write(".mara/config.toml", factsConfig());
    const note = [["line\nbreak\ttab"]];
    for (const complete of [[], ["note"]]) {
      for (const relation of FACT_RELATIONS) {
        const args = { name: relation, input: { note }, complete, limit: 100 };
        const expected = await workspace.request("query_execute", args);
        assert.equal(expected.error, undefined, JSON.stringify(expected));
        assert.equal(expected.rows.length > 0, relation !== "r_complete" || complete.length > 0, relation);
      }
    }
    // A rule that compares a `Mid` with an `Id` does not compile.
    await workspace.write(".mara/rules/facts.dl", `${FACTS}r_note(m, i) :- item(m, _, i, _, _, _), m = i.\n`);
    const failed = await workspace.request("query_execute", { name: "r_note", input: { note: "x" } });
    assert.equal(failed.error.code, "program-failed", JSON.stringify(failed));
    assert.equal(failed.error.diagnostics[0].code, "program-error", JSON.stringify(failed));
  });

  test("the scan hash and inputs follow an ignore rule that changes no item, and no document edit", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    await declare(workspace, SCAN, SCAN_ENTRIES);
    const rows = async (name: string): Promise<string[][]> => {
      const result = await workspace.request("query_execute", { name, limit: 100 });
      assert.equal(result.error, undefined, JSON.stringify(result));
      assert.equal(result.next_cursor, null, JSON.stringify(result));
      return result.rows.map((row: Json) => row.values);
    };
    const scan = async () => {
      const items = await workspace.request("item_list");
      const hashes = await rows("r_hash");
      assert.equal(hashes.length, 1, JSON.stringify(hashes));
      return { items, hash: hashes[0][0], inputs: await rows("r_input") };
    };
    const original = await scan();

    const document = workspace.supplied.files.get("docs/a.mara.md")!.toString("utf8");
    await workspace.write("docs/a.mara.md", document.replace("### Héllo", "### Edited"));
    const edited = await scan();
    assert.notDeepEqual(edited.items, original.items);
    assert.equal(edited.hash, original.hash);
    assert.deepEqual(edited.inputs, original.inputs);

    await workspace.write("docs/.gitignore", "absent.mara.md\n");
    const ignoring = await scan();
    assert.deepEqual(ignoring.items, edited.items);
    assert.notEqual(ignoring.hash, original.hash);
    const isRule = ([kind, name, path]: string[]) =>
      kind === "file" && name === "gitignore" && path === "docs/.gitignore";
    assert.equal(ignoring.inputs.filter(isRule).length, 1, JSON.stringify(ignoring.inputs));
    assert.deepEqual(ignoring.inputs.filter((row) => !isRule(row)), original.inputs);

    await workspace.remove("docs/.gitignore");
    assert.deepEqual(await scan(), edited);
  });

  test("two declared programs with the same text are two runs, as in CLI direct mode", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    for (const name of ["a.dl", "b.dl"]) {
      await workspace.write(`.mara/rules/${name}`, ".decl ready(n: number)\nready(1).\n");
    }
    await workspace.request("project_validate");
    const ours = await workspace.browser("project_validate", {}, { debugStats: true });
    assert.equal(ours.stats.program_runs, 0, "the second validation reads the kept outcomes");
    const fresh = await Compared.create(suite.page, "programs");
    for (const name of ["a.dl", "b.dl"]) {
      await fresh.write(`.mara/rules/${name}`, ".decl ready(n: number)\nready(1).\n");
    }
    const first = await fresh.browser("project_validate", {}, { debugStats: true });
    assert.equal(first.stats.program_runs, 2, JSON.stringify(first));
    assert.equal(cliStats(fresh.root, "project_validate").program_runs, 2);
  });

  test("integer arithmetic at the limits of 32 bits gives the rows of CLI direct mode", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    const checks =
      ", 2147483647 + 2 = -2147483647, -2147483648 - 2 = 2147483646, 2147483647 * 2 = -2, " +
      "-2147483648 * 2 = 0, 1 bshl 31 = -2147483648, -2147483648 bshr 31 = -1, " +
      '-2147483648 bshru 31 = 1, strlen("hé") = 3, to_number("0x10") = 16';
    await declare(workspace, admitted(checks), bothSeverities("p.dl", "bad"));
    const validated = await workspace.request("project_validate");
    assert.equal(validated.diagnostics.filter((d: Json) => d.code === "as-error").length, 2, JSON.stringify(validated));
    await workspace.request("query_execute", { name: "as-query" });
  });
});
