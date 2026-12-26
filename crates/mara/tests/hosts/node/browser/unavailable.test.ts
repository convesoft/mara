// The browser workspace's part of unavailable capabilities: what the browser cannot do is reported
// as unavailable, never as a partial result. `library/parity.test.ts` covers Chromium through the
// daemon.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import type { ServerResponse } from "node:http";
import { join } from "node:path";
import { describe, test } from "vitest";

import {
  type Arguments,
  type Json,
  browserSuite,
  env,
  openPage,
  requireSouffle,
} from "../support/hosts.ts";
import { CODE_ENTRIES, CODE_PROGRAM, PROGRAMS_LINE, admitted, bothSeverities, declare, entriesFail } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

/** Whether `value` is an `unavailable-grammar` diagnostic: the error of an edit has no path. */
function isUnavailableGrammar(value: Json): boolean {
  return value.code === "unavailable-grammar" && value.path !== undefined;
}

/**
 * `value` with the message of each `unavailable-grammar` diagnostic left out: the workspace's
 * says that the browser cannot load grammars.
 */
function grammarMessages(value: Json, browser: boolean): Json {
  if (Array.isArray(value)) {
    return value.map((element) => grammarMessages(element, browser));
  }
  if (value && typeof value === "object") {
    const unavailable = isUnavailableGrammar(value);
    if (unavailable && browser) {
      assert.match(value.message, /the browser cannot load grammars/);
    }
    return Object.fromEntries(
      Object.entries(value)
        .filter(([key]) => !(unavailable && key === "message"))
        .map(([key, member]) => [key, grammarMessages(member, browser)]),
    );
  }
  return value;
}

/** The `unavailable-grammar` diagnostics that `value` holds. */
function unavailableGrammars(value: Json): Json[] {
  if (Array.isArray(value)) {
    return value.flatMap(unavailableGrammars);
  }
  if (value && typeof value === "object") {
    const own = isUnavailableGrammar(value) ? [value] : [];
    return own.concat(Object.values(value).flatMap(unavailableGrammars));
  }
  return [];
}

/** The reply `expected` to the call `name` with `args` must hold a diagnostic of a grammar. */
function reportsGrammars(name: string, args: Arguments, expected: Json) {
  const shown = `${name} ${JSON.stringify(args)} reported no unavailable grammar: ${JSON.stringify(expected)}`;
  assert.ok(unavailableGrammars(expected).length > 0, shown);
}

describe("a browser workspace reports what it cannot do as unavailable", { timeout: 300_000 }, () => {
  const suite = browserSuite();

  for (const [fixture, name, args] of [
    ["workspace", "project_init", {}],
    ["workspace", "project_init", [1]],
    ["workspace", "project_init", { template: "lean" }],
    ["workspace", "project_init", { template: "engineering" }],
    ["workspace", "project_init", { template: "empty" }],
    ["legacy", "project_convert", {}],
  ] as [string, string, Arguments][]) {
    test(`${name} ${JSON.stringify(args)} fails with unavailable-operation and changes nothing`, async () => {
      const workspace = await Compared.create(suite.page, fixture);
      const { error } = await workspace.browser(name, args);
      assert.equal(error?.code, "unavailable-operation", JSON.stringify(error));
      assert.match(error.message, new RegExp(`\`${name.replace("_", " ")}\``));
      assert.deepEqual(await workspace.export(), []);
    });
  }

  test("each operation that reads code gives CLI direct mode's result without the grammars", async () => {
    const workspace = await Compared.create(suite.page, "grammars");
    const requests = [
      ["relation_list", { node: "REQ-LOGIN", relation: ["implemented_by"] }],
      ["relation_list", { node: "src/login.rs:12" }],
      ["get", { node: "src/login.rs:12" }],
      // More lines than the browser's 32-bit `usize` holds.
      ["get", { node: "src/login.rs:5000000000" }, "unknown-node"],
      ["get", { node: "scripts/tool.py" }],
      ["project_validate", {}],
      ["item_rename", { "id-or-mid": "REQ-LOGIN", "new-id": "REQ-SIGN-IN" }, "unavailable-grammar"],
      ["item_delete", { item: "REQ-INLINE" }, "unavailable-grammar"],
      ["project_validate", {}],
    ] as [string, Arguments, string?][];
    for (const [name, args, error] of requests) {
      const expected = await workspace.request(name, args, { error, normalize: grammarMessages });
      // No grammar could give the file that line.
      if (error !== "unknown-node") {
        reportsGrammars(name, args, expected);
      }
      if (name === "project_validate") {
        assert.equal(expected.valid, false, JSON.stringify(expected));
      }
      if (error === "unavailable-grammar") {
        assert.deepEqual(await workspace.export(), []);
      }
    }
    await workspace.sameFiles();
  });

  test("each operation that reads code only for a program gives CLI direct mode's result without the grammars", async () => {
    requireSouffle();
    const workspace = await Compared.create(suite.page, "grammars");
    const config = workspace.supplied.files.get(".mara/config.toml")!.toString("utf8");
    await workspace.write(".mara/rules/code.dl", CODE_PROGRAM);
    await workspace.write(".mara/config.toml", config + CODE_ENTRIES);
    for (const [name, args] of [
      ["project_validate", {}],
      ["query_execute", { name: "implemented" }],
      ["query_execute", { name: "complete" }],
      ["query_view", { name: "implemented-view" }],
      ["query_gate", { name: "implemented-gate", id: ["REQ-LOGIN", "REQ-AUDIT"] }],
      ["item_validate", { "id-or-mid": "REQ-LOGIN" }],
      ["query_report", { name: "unimplemented", id: "REQ-LOGIN" }],
    ] as [string, Arguments][]) {
      const expected = await workspace.request(name, args, { normalize: grammarMessages });
      reportsGrammars(name, args, expected);
      if (["query_execute", "query_view", "query_report"].includes(name)) {
        assert.deepEqual(expected.rows, [], JSON.stringify(expected));
      }
    }
  });

  for (const [what, answer] of [
    ["answered with status 404", (response: ServerResponse) => response.writeHead(404).end()],
    [
      "truncated",
      (response: ServerResponse) => {
        const module = readFileSync(join(env("MARA_BROWSER_PACKAGE"), "souffle.wasm"));
        response.writeHead(200, { "content-type": "application/wasm" });
        response.end(module.subarray(0, module.length >> 1));
      },
    ],
  ] as [string, (response: ServerResponse) => void][]) {
    test(`a Soufflé module ${what} is a fault without a line for each declared program`, async () => {
      requireSouffle();
      suite.server.answer("/package/souffle.wasm", answer);
      // A page of its own, in a new context, which has fetched no module before.
      const fresh = await openPage(suite.browser, suite.server);
      try {
        const workspace = await Compared.create(fresh, "programs");
        await workspace.write(".mara/rules/q.dl", '.include "mara.dl"\n.decl other(m: Mid)\nother(m) :- item(m, _, _, _, _, _).\n');
        await declare(workspace, admitted(""), bothSeverities("p.dl", "bad"));
        const before = await workspace.export();
        const validated = (await workspace.browser("project_validate")).result;
        assert.equal(validated?.valid, false, JSON.stringify(validated));
        assert.deepEqual(
          validated.diagnostics.map((d: Json) => [d.code, d.path, d.line, d.message.split(":")[0]]),
          [
            ["program-fault", ".mara/config.toml", PROGRAMS_LINE, ".mara/rules/p.dl"],
            ["program-fault", ".mara/config.toml", PROGRAMS_LINE, ".mara/rules/q.dl"],
          ],
          JSON.stringify(validated),
        );
        for (const diagnostic of validated.diagnostics) {
          assert.match(diagnostic.message, /Soufflé's WebAssembly module/);
        }
        await entriesFail(workspace, validated.diagnostics[0], what);
        assert.deepEqual(await workspace.export(), before);
      } finally {
        suite.server.answer("/package/souffle.wasm", null);
        await fresh.close();
      }
    });
  }
});
