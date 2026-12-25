// Compare embedded and daemon clients with direct CLI calls on independent project copies. Drive
// the HTTP listener from Chromium. `operations.test.ts` sends every document operation to all hosts.

import assert from "node:assert/strict";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { beforeAll, describe, test } from "vitest";

import { CODE_ENTRIES, CODE_PROGRAM } from "../support/programs.ts";
import {
  type Arguments,
  type Json,
  NO_WORK,
  cli,
  copy,
  encode,
  filesOf,
  fixture,
  requireSouffle,
} from "../support/hosts.ts";
import { daemon, daemonsOfTest, startClient, status, unchanged } from "../support/library.ts";
import { mcpDirect, restore, toolList } from "../support/lockstep.ts";
import { browserTools, emptyDir, maraBin, paritySuite } from "../support/parity.ts";

// Node loads this module itself, as the module says.
const { clientCalls } = createRequire(import.meta.url)(
  "../support/client-calls.mts",
) as typeof import("../support/client-calls.mts");

describe("the Node and browser hosts answer as CLI direct mode", { timeout: 1_800_000 }, () => {
  const corpus = fixture("corpus");
  const legacy = fixture("legacy");
  const roots: Record<string, string> = {};
  const { serve, open, node, listening, page } = paritySuite(() => [roots.http, roots.legacy, roots.args]);

  beforeAll(() => {
    roots.http = copy(corpus.root);
    roots.legacy = copy(legacy.root);
    roots.args = copy(corpus.root);
    const path = "docs/unfixed.mara.md";
    writeFileSync(
      join(roots.args, path),
      "## Unfixed\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-UNFIXED |\n| Status | Draft |\n\nNeeds an anchor.\n",
    );
    const control = copy(roots.args);
    assert.equal(cli(control, "project_fix").status, 0);
    assert.notDeepEqual(filesOf(control).get(path), filesOf(roots.args).get(path));
  });

  test("a page of another origin is refused, and one of the allowed origin is served", async () => {
    const { url, token } = await listening();
    const second = await open(await serve());
    assert.deepEqual(await second.harness("connect", url, token, roots.http), {});
    const refused = await second.harness("daemonRun", "item_list", { limit: 3 });
    assert.equal(refused.error?.name, "TypeError", JSON.stringify(refused));
    assert.deepEqual(status(maraBin).sessions, [], "a refused request opened a session");

    const first = await page();
    assert.deepEqual(await first.harness("connect", url, token, roots.http), {});
    const served = await first.harness("daemonRun", "item_list", { limit: 3 });
    assert.deepEqual(served, { result: cli(roots.http, "item_list", { limit: 3 }).json });
  });

  for (const host of ["Node", "Workspace", "DaemonClient"]) {
    test(`${host} handles JavaScript arguments and options`, async () => {
      const original = filesOf(roots.args);
      let calls: Awaited<ReturnType<typeof clientCalls>>;
      if (host === "Node") {
        const { embedded } = await node();
        calls = await clientCalls({ library: join(embedded.dir, "library.mjs"), project: roots.args });
      } else {
        const browserPage = await page();
        const library = "/package/index.js";
        if (host === "Workspace") {
          // The library creates its workspace beside one that stays open on the page, and each
          // answers for its own files.
          assert.deepEqual(await browserPage.harness("create", encode(filesOf(roots.http))), {});
          calls = await browserPage.page.evaluate(clientCalls, { library, files: encode(original) });
          const beside = await browserPage.harness("run", "item_list", { limit: 3 });
          assert.deepEqual(beside, { result: cli(roots.http, "item_list", { limit: 3 }).json });
          assert.deepEqual(await browserPage.harness("close"), {});
        } else {
          const { url, token } = await listening();
          const before = status(maraBin).served;
          const start = browserPage.requests.length;
          const connection = { url, token, project: roots.args };
          calls = await browserPage.page.evaluate(clientCalls, { library, connection });
          const sent = browserPage.requests.slice(start).filter((request) => request === url + "/operation");
          assert.equal(sent.length, 13, "only valid calls and unavailable operations reached the listener");
          assert.equal(status(maraBin).served - before, 9, "only valid calls ran");
        }
        for (const error of [calls.init, calls.convert, calls.boxedArgs, calls.unavailable]) {
          assert.equal(error.maraError, true);
          assert.equal(error.code, "unavailable-operation");
          assert.deepEqual(error.stats, NO_WORK);
        }
      }
      unchanged(roots.args, original);
      if (host === "Workspace") {
        assert.deepEqual(calls.changes, []);
      }
      assert.deepEqual(calls.nullArgs, cli(roots.args, "schema_list", {}).json);
      assert.deepEqual(calls.nullOptions, cli(roots.args, "item_list", { limit: 1 }).json);
      const withoutInput = cli(roots.args, "query_execute", { name: "requirement-basis", limit: 1 });
      assert.equal(withoutInput.status, 0);
      assert.deepEqual(calls.omitted, withoutInput.json);
      assert.deepEqual(calls.nullInput, withoutInput.json);
      const search = cli(roots.args, "search", { query: "Goal", type: ["Goal"], limit: 1 });
      assert.equal(search.status, 0);
      assert.deepEqual(calls.search, search.json);
      const iso = new Date(0).toISOString();
      const isoSearch = cli(roots.args, "search", { query: iso });
      assert.equal(isoSearch.status, 0);
      assert.deepEqual(calls.isoSearch, isoSearch.json);
      for (const [candidate, result] of [["abc😀", calls.inline], [iso, calls.isoInline]]) {
        const inline = cli(roots.args, "query_execute", {
          name: "verification-status",
          limit: 1,
          input: { candidate, verification_result: [] },
        });
        assert.equal(inline.status, 0);
        assert.deepEqual(result, inline.json);
      }
      const rows = cli(roots.args, "query_execute", {
        name: "verification-status",
        limit: 1,
        input: { candidate: [["abc\ud83d\ude00\\ud800"]], verification_result: [] },
      });
      assert.equal(rows.status, 0);
      assert.deepEqual(calls.rows, rows.json);
      assert.equal(calls.conversions, 0);
      for (const { debugStats, rejected } of calls.refusals) {
        for (const [key, error] of Object.entries(rejected)) {
          assert.equal(error.maraError, true, key);
          assert.equal(error.code, "invalid-argument", key);
          assert.equal(error.reply.error.code, error.code);
          assert.equal(error.hasStats, debugStats === true, key);
          assert.deepEqual(error.stats, debugStats ? NO_WORK : undefined, key);
        }
      }
    });
  }

  test("the browser's daemon client declares the parameters of mara mcp's tools", () => {
    const kinds: Record<string, string> = { string: "string", integer: "integer" };
    const tools = toolList(roots.legacy);
    for (const tool of tools) {
      const declared = browserTools[tool.name];
      assert.ok(declared, `the browser's client lacks ${tool.name}`);
      const properties = tool.inputSchema.properties;
      const names = [...declared.arguments, ...Object.keys(declared.options)].sort();
      assert.deepEqual(names, Object.keys(properties).sort(), tool.name);
      for (const argument of declared.arguments) {
        assert.equal(properties[argument].type, "string", `${tool.name} ${argument}`);
      }
      const required = tool.inputSchema.required ?? [];
      assert.deepEqual(
        [...required].sort(),
        [...declared.arguments, ...(declared.required ?? [])].sort(),
        `${tool.name}: the required parameters`,
      );
      for (const [option, kind] of Object.entries(declared.options)) {
        const schema = properties[option];
        const expected =
          schema.type === "array"
            ? `${schema.items.type}s`
            : schema.type === "object"
              ? "inputs"
              : kinds[schema.type];
        assert.equal(kind, expected, `${tool.name} ${option}`);
      }
    }
    assert.equal(Object.keys(browserTools).length, tools.length);
  });

  test("the Node library withholds fallback links and code completeness", async () => {
    requireSouffle();
    const { embedded, through } = await node();
    // A client that finds no daemon runs its first call in-process. Start the package's daemon, so
    // that it answers every call of the client that uses it.
    daemon(through.mara, ["start"]);
    const supplied = fixture("grammars");
    const control = copy(supplied.root);
    mkdirSync(join(control, ".mara/rules"), { recursive: true });
    writeFileSync(join(control, ".mara/rules/code.dl"), CODE_PROGRAM);
    writeFileSync(join(control, ".mara/config.toml"), supplied.files.get(".mara/config.toml") + CODE_ENTRIES);
    for (const [installation, noDaemon] of [
      [embedded, true],
      [through, false],
    ] as const) {
      const client = startClient(installation, { options: { project: copy(control), noDaemon } });
      try {
        for (const name of ["implemented", "complete"]) {
          const expected = cli(control, "query_execute", { name }).json;
          assert.deepEqual(expected.rows, []);
          assert.ok(expected.diagnostics.some((d: Json) => d.code === "unavailable-grammar"));
          const before = status(through.mara).served;
          const answer = await client.run("query_execute", { name });
          assert.deepEqual(answer.result, expected);
          assert.equal(status(through.mara).served - before, noDaemon ? 0 : 1, `${name}: the daemon's answers`);
        }
      } finally {
        await client.close();
      }
    }
  });

  test("the Node library refuses edits when pinned grammars are missing", async () => {
    const { embedded, through } = await node();
    daemon(through.mara, ["start"]);
    const supplied = fixture("grammars");
    const control = copy(supplied.root);
    for (const [installation, noDaemon] of [
      [embedded, true],
      [through, false],
    ] as const) {
      const root = copy(supplied.root);
      const client = startClient(installation, { options: { project: root, noDaemon } });
      try {
        for (const [name, args] of [
          ["item_rename", { "id-or-mid": "REQ-LOGIN", "new-id": "REQ-SIGN-IN" }],
          ["item_delete", { item: "REQ-INLINE" }],
        ] as [string, Arguments][]) {
          const expected = cli(control, name, args);
          assert.equal(expected.json.error?.code, "unavailable-grammar");
          const before = status(through.mara).served;
          const answer = await client.run(name, args);
          assert.deepEqual(answer.error?.reply, expected.json);
          assert.equal(status(through.mara).served - before, noDaemon ? 0 : 1, `${name}: the daemon's answers`);
          unchanged(root, supplied.files);
        }
      } finally {
        await client.close();
      }
    }
  });

  test("project init and convert run in the Node client's process as in direct mode", async () => {
    const { embedded, through } = await node();
    for (const [installation, noDaemon] of [
      [embedded, true],
      [through, false],
    ] as const) {
      const daemons = daemonsOfTest();
      for (const [name, source] of [
        ["project_init", null],
        ["project_convert", legacy.root],
      ] as [string, string | null][]) {
        const root = source ? copy(source) : emptyDir("init");
        const expectedRoot = source ? copy(source) : emptyDir("init");
        const client = startClient(installation, { options: { project: root, noDaemon } });
        try {
          const answer = await client.run(name, {});
          assert.equal(answer.promised, true, name);
          const expected = cli(expectedRoot, name, {});
          assert.deepEqual(answer.result ?? answer.error?.reply, expected.json, `${name} (${noDaemon})`);
        } finally {
          await client.close();
        }
        unchanged(root, filesOf(expectedRoot));
      }
      assert.deepEqual(daemonsOfTest(), daemons, "a request that runs in-process reached a daemon");
    }
  });

  test("Chromium through the daemon reports project init and convert as unavailable", async () => {
    const { url, token } = await listening();
    const browserPage = await page();
    const legacyBefore = filesOf(roots.legacy);
    const httpBefore = filesOf(roots.http);
    for (const [root, name, args] of [
      [roots.http, "project_init", {}],
      [roots.http, "project_init", { template: "lean" }],
      [roots.http, "project_init", { template: "engineering" }],
      [roots.http, "project_init", { template: "empty" }],
      // Arguments of no shape: the operation is unavailable before they are read.
      [roots.http, "project_init", [1]],
      [roots.legacy, "project_convert", {}],
    ] as [string, string, Arguments][]) {
      assert.deepEqual(await browserPage.harness("connect", url, token, root), {});
      const before = status(maraBin).served;
      const { error } = await browserPage.harness("daemonRun", name, args, { debugStats: true });
      assert.equal(error?.code, "unavailable-operation", JSON.stringify(error));
      assert.deepEqual(error.stats, NO_WORK);
      assert.match(error.message, new RegExp(`\`${name.replace("_", " ")}\``));
      assert.equal(status(maraBin).served, before);
    }
    unchanged(roots.legacy, legacyBefore);
    unchanged(roots.http, httpBefore);
  });

  test("a failure that ran nothing reports no work when the call asked for debug stats", async () => {
    const { embedded } = await node();
    // The library refuses an option of the client itself; the addon an undeclared option.
    const refusedClient = startClient(embedded, { options: { project: 5 } });
    const client = startClient(embedded, { options: { project: roots.legacy, noDaemon: true } });
    try {
      const refused = await refusedClient.run("item_list", {}, { debugStats: true });
      assert.equal(refused.error?.code, "invalid-argument", JSON.stringify(refused));
      assert.deepEqual(refused.error.stats, NO_WORK);
      const undeclared = await client.run("item_list", { undeclared: 1 }, { debugStats: true });
      assert.equal(undeclared.error?.code, "invalid-argument", JSON.stringify(undeclared));
      assert.deepEqual(undeclared.error.stats, NO_WORK);
    } finally {
      await refusedClient.close();
      await client.close();
    }
  });

  test("the browser's daemon client reports no work for a failure that ran nothing", async () => {
    const { url, token } = await listening();
    const browserPage = await page();
    assert.deepEqual(await browserPage.harness("connect", url, token, roots.legacy), {});
    const before = status(maraBin).served;
    const undeclared = await browserPage.harness("daemonRun", "item_list", { undeclared: 1 }, { debugStats: true });
    assert.equal(undeclared.error?.code, "invalid-argument", JSON.stringify(undeclared));
    assert.deepEqual(undeclared.error.stats, NO_WORK);
    // A value that the listener refuses, as `mara mcp` refuses it.
    const value = await browserPage.harness("daemonRun", "item_list", { limit: 0 }, { debugStats: true });
    assert.equal(value.error?.code, "invalid-argument", JSON.stringify(value));
    assert.equal(value.error.message, mcpDirect(roots.legacy, "item_list", { limit: 0 }).json.error.message);
    assert.deepEqual(value.error.stats, NO_WORK);
    assert.deepEqual(await browserPage.harness("connect", url, "0".repeat(64), roots.legacy), {});
    const refused = await browserPage.harness("daemonRun", "item_list", {}, { debugStats: true });
    assert.equal(refused.error?.code, "refused", JSON.stringify(refused));
    assert.deepEqual(refused.error.stats, NO_WORK);
    assert.equal(status(maraBin).served, before);
  });

  test("an unbound client runs each call in the working directory it was made in", async () => {
    const { embedded } = await node();
    const a = copy(corpus.root);
    const b = emptyDir("other");
    assert.equal(cli(b, "project_init", {}).status, 0);
    const client = startClient(embedded, { cwd: a, options: { noDaemon: true } });
    try {
      // More calls than libuv's pool has threads, so that some wait for one after the change.
      const calls = Array.from({ length: 8 }, () => client.run("item_list", { limit: 3 }));
      await client.chdir(b);
      const expected = cli(a, "item_list", { limit: 3 }).json;
      for (const answer of await Promise.all(calls)) {
        assert.deepEqual(answer.result, expected);
      }
      assert.notDeepEqual(cli(b, "item_list", { limit: 3 }).json, expected);
    } finally {
      await client.close();
    }
  });

  test("the embedded client's read after an edit returns direct mode's result on the edited files", async () => {
    const { embedded } = await node();
    const root = copy(corpus.root);
    const expectedRoot = copy(corpus.root);
    const client = startClient(embedded, { options: { project: root, noDaemon: true } });
    try {
      const document = [...filesOf(root).keys()].find((path) => path.endsWith(".mara.md"))!;
      const read = { node: document };
      const first = await client.run("get", read);
      assert.deepEqual(first.result, cli(expectedRoot, "get", read).json);
      const edited = Buffer.concat([filesOf(root).get(document)!, Buffer.from("\nAn edited line.\n")]);
      restore(root, new Map([...filesOf(root), [document, edited]]));
      restore(expectedRoot, new Map([...filesOf(expectedRoot), [document, edited]]));
      const second = await client.run("get", read);
      const expected = cli(expectedRoot, "get", read).json;
      assert.deepEqual(second.result, expected);
      assert.notDeepEqual(second.result, first.result, "the edit changed nothing that the read returns");
    } finally {
      await client.close();
      rmSync(root, { recursive: true });
    }
  });
});
