// The 1× corpus row of host comparisons: a browser workspace supplied with the corpus of the
// performance harness runs every query and view of the `engineering` template, `query gate` with
// the corpus's gate inputs and `query report` of its failing row, and gives the rows of CLI direct
// mode: Soufflé's WebAssembly and native builds give the same outputs.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Browser } from "playwright";
import { afterAll, beforeAll, describe, test } from "vitest";

import {
  type Arguments,
  type Json,
  type Page,
  type Server,
  cli,
  env,
  launchBrowser,
  openPage,
  requireSouffle,
  startServer,
} from "../support/hosts.ts";
import { Compared } from "../support/workspace.ts";

describe("a browser workspace evaluates the engineering template as CLI direct mode", { timeout: 600_000 }, () => {
  let server: Server;
  let browser: Browser;
  let page: Page;
  const described = JSON.parse(readFileSync(join(env("MARA_HOSTS_FIXTURES"), "corpus.json"), "utf8"));

  beforeAll(async () => {
    requireSouffle();
    server = await startServer();
    browser = await launchBrowser();
    page = await openPage(browser, server);
  });

  afterAll(async () => {
    await page?.close();
    await browser?.close();
    await server?.close();
  });

  test("every query and view, the gate with the corpus's inputs and the report of its failing row", async () => {
    const workspace = await Compared.create(page, "corpus");
    const results = JSON.parse(workspace.supplied.files.get(described.results)!.toString("utf8"));
    const supplied: Arguments = {
      candidate: described.candidate,
      verification_result: results,
      validation_context: [],
      validation_result: [],
    };
    const entries = cli(workspace.root, "query_list").json.entries;
    let rows = 0;
    for (const entry of entries.filter(({ kind }: Json) => kind === "query" || kind === "view")) {
      const input = Object.fromEntries(entry.inputs.map((name: string) => [name, supplied[name]]));
      const args = { name: entry.name, ...(entry.inputs.length > 0 ? { input } : {}), limit: 100 };
      const operation = entry.kind === "view" ? "query_view" : "query_execute";
      // Every page, each read with the cursor that the previous page gave.
      for (let cursor = null, first = true; first || cursor !== null; first = false) {
        const expected = await workspace.request(operation, { ...args, cursor });
        assert.equal(expected.error, undefined, `${entry.name}: ${JSON.stringify(expected.error)}`);
        rows += (expected.rows ?? []).length;
        cursor = expected.next_cursor ?? null;
      }
    }
    assert.ok(rows > 0, "the queries and views gave no row");
    const verified = {
      name: "verified",
      id: [described.gate_requirement],
      input: { candidate: described.candidate, verification_result: results },
    };
    const partial = await workspace.request("query_gate", verified);
    assert.equal(partial.gate.outcome, "unavailable");
    const gate = await workspace.request("query_gate", { ...verified, complete: ["verification_result"] });
    assert.equal(gate.gate.outcome, "passed", JSON.stringify(gate));
    const report = await workspace.request("query_report", {
      name: "implementation-ready",
      id: described.retired_requirement,
    });
    assert.equal(report.report.outcome, "failed", JSON.stringify(report));
  });

  test("a validation needs all shards to pass, but one failure settles it", async () => {
    const workspace = await Compared.create(page, "corpus");
    const listed = await workspace.request("item_list", { type: ["validation"], limit: 1 });
    const id = listed.items[0].id;
    const stamps = await workspace.request("query_execute", { name: "result-stamps", id: [id] });
    const [, validation, target, checkRevision, targetRevision] = stamps.rows[0].values;
    const stamp = [validation, target, "prod", checkRevision, targetRevision];
    const input = {
      candidate: described.candidate,
      verification_result: [],
      validation_context: [[id, "prod"]],
      validation_result: [[...stamp, "pass"]],
    };
    const gate = { name: "release-ready", id: [id], input };
    const partial = await workspace.request("query_report", { ...gate, id });
    assert.equal(partial.report.outcome, "unavailable");
    assert.equal(partial.rows[0].relation, "validation_result_unavailable");
    assert.ok(partial.rows[0].proof);
    const complete = await workspace.request("query_gate", { ...gate, complete: ["validation_result"] });
    assert.equal(complete.gate.outcome, "passed");
    input.validation_result.push([...stamp, "fail"]);
    const mixed = await workspace.request("query_gate", gate);
    assert.equal(mixed.gate.outcome, "failed");
  });
});
