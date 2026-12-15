// Compare embedded and daemon clients with direct CLI calls on independent project copies. Drive
// the HTTP listener from Chromium.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";

import { CODE_ENTRIES, CODE_PROGRAM } from "../support/programs.mjs";
import { agentWork } from "../support/agent-work.mjs";
import {
  cli,
  copy,
  encode,
  filesOf,
  fixture,
  launchBrowser,
  openPage,
  requireSouffle,
  startServer,
  testDir,
} from "../support/hosts.mjs";
import {
  clientEnv,
  daemon,
  daemonsOfTest,
  install,
  pathWithoutMara,
  startClient,
  status,
  stopDaemons,
  waitFor,
} from "../support/library.mjs";
import {
  Lockstep,
  diskHost,
  mcpDirect,
  printedModule,
  restore,
  toolList,
  workspaceHost,
} from "../support/lockstep.mjs";
import { tools as browserTools } from "../../../../../../packages/mara-browser/daemon.js";

/** The build's `mara`, whose daemon listens for the test's pages: no case of it needs the addon. */
const maraBin = process.env.MARA_BIN;

const served = (name) => !browserTools[name].inProcess;

/** The work of a call that ran nothing. */
const NO_WORK = {
  format_version: 1,
  file_reads: 0,
  hashes: 0,
  parses: 0,
  snapshot_builds: 0,
  code_scans: 0,
  subprocess_spawns: 0,
  check_steps: 0,
  program_runs: 0,
};

/** A new empty directory of the test. */
function emptyDir(name) {
  const parent = join(testDir, "empty");
  mkdirSync(parent, { recursive: true });
  return mkdtempSync(join(parent, `${name}-`));
}

/** `make()` once, on the first call; its failure fails every later call too. */
function once(make) {
  let made;
  return () => (made ??= make());
}

/** The files of `root` must be `before`, byte for byte. */
function unchanged(root, before) {
  const after = filesOf(root);
  assert.deepEqual([...after.keys()], [...before.keys()]);
  for (const [path, bytes] of after) {
    assert.ok(bytes.equals(before.get(path)), path);
  }
}

/**
 * The daemon's `served` rose by `count` across each call, under the same process. With
 * `nonExecutable`, `mara` cannot be executed while the call runs.
 */
function servedBy(mara, pid, { nonExecutable = false } = {}) {
  return {
    before: () => {
      const now = status(mara);
      assert.equal(now.pid, pid);
      if (nonExecutable) {
        chmodSync(mara, 0o644);
      }
      return now.served;
    },
    after: (before, count, shown) => {
      if (nonExecutable) {
        chmodSync(mara, 0o755);
      }
      const now = status(mara);
      assert.equal(now.pid, pid);
      assert.equal(now.served - before, count, `${shown}: the requests the daemon answered`);
    },
  };
}

// Build these arguments in the caller's realm. JSON IPC would drop the function and undefined.
async function clientCalls({ library, project, files, connection }) {
  const api = await import(library);
  let client;
  if (files) {
    client = await api.createWorkspace(
      files.map(({ path, contents }) => ({ path, contents: Uint8Array.fromBase64(contents) })),
    );
  } else if (connection) {
    client = api.connectDaemon(connection);
  } else {
    client = api.createClient({ project, noDaemon: true });
  }
  const run = async (name, args, options = { debugStats: true }) => {
    const promise = client.run(name, args, options);
    try {
      return await promise;
    } catch (error) {
      return {
        maraError: error instanceof api.MaraError,
        code: error.code,
        reply: error.reply,
        hasStats: Object.hasOwn(error, "stats"),
        stats: error.stats,
      };
    }
  };
  const cycle = [];
  cycle.push(cycle);
  const query = (candidate) => ({
    __proto__: null,
    name: "verification-status",
    limit: 1,
    input: { __proto__: null, candidate, verification_result: [] },
  });
  try {
    const refusals = [];
    const dates = { date: new Date(0), invalidDate: new Date(NaN) };
    const iso = dates.date.toISOString();
    let conversions = 0;
    const custom = {
      toJSON() {
        conversions++;
        return "abc";
      },
    };
    // Exercise stats omission once per client. Check every refusal with counters enabled.
    for (const options of [null, { debugStats: false }]) {
      const error = await run("item_list", { limit: NaN }, options);
      refusals.push({ debugStats: options?.debugStats, rejected: { nan: error } });
    }
    const options = { debugStats: true };
    const rejected = {
      nonString: await run(["item_list"], { limit: 1 }, options),
      nonCloneable: await run("item_list", { limit: () => 1 }, options),
      symbol: await run("query_execute", query([[Symbol()]]), options),
      bigInt: await run("query_execute", query([[1n]]), options),
      cycle: await run("query_execute", query(cycle), options),
      nan: await run("item_list", { limit: NaN }, options),
      positive: await run("item_list", { limit: Infinity }, options),
      negative: await run("item_list", { limit: -Infinity }, options),
      boxedNan: await run("item_list", { limit: new Number(NaN) }, options),
      boxedOne: await run("item_list", { limit: new Number(1) }, options),
      boxedQuery: await run("search", { query: new String("Goal") }, options),
      boxedFilter: await run("item_list", { type: [new String("Goal")] }, options),
      boxedInline: await run("query_execute", query(new String("abc")), options),
      boxedCell: await run("query_execute", query([[new String("abc😀")]]), options),
      loneHigh: await run("query_execute", query([["\ud800"]]), options),
      loneLow: await run("query_execute", query([["\udfff"]]), options),
      boxedText: await run("query_execute", query([[new String("\ud800")]]), options),
      loneKey: await run("query_execute", query([[{ "\ud800": 1 }]]), options),
      custom: await run("query_execute", query([[custom]]), options),
    };
    for (const [kind, value] of Object.entries({
      boxedString: new String(""),
      boxedNumber: new Number(1),
      boxedBoolean: new Boolean(false),
      boxedBigInt: Object(1n),
      ...dates,
    })) {
      rejected[`${kind}Args`] = await run("project_fix", value, options);
      rejected[`${kind}Inputs`] = await run(
        "query_execute",
        { name: "requirement-basis", input: value },
        options,
      );
    }
    for (const [kind, date] of Object.entries(dates)) {
      rejected[`${kind}Query`] = await run("search", { query: date }, options);
      rejected[`${kind}Node`] = await run("get", { node: date }, options);
      rejected[`${kind}Cursor`] = await run("item_list", { cursor: date }, options);
      rejected[`${kind}Filter`] = await run("item_list", { type: [date] }, options);
      rejected[`${kind}Inline`] = await run("query_execute", query(date), options);
    }
    refusals.push({ debugStats: true, rejected });
    return {
      refusals,
      conversions,
      changes: await client.export?.(),
      nullArgs: await run("schema_list", null, null),
      nullInput: await run("query_execute", { name: "requirement-basis", limit: 1, input: null }, null),
      nullOptions: await run("item_list", { limit: 1, cursor: null }, null),
      omitted: await run(
        "query_execute",
        { name: "requirement-basis", limit: 1, input: { a: undefined } },
        null,
      ),
      search: await run("search", { query: "Goal", type: ["Goal"], limit: 1 }, null),
      isoSearch: await run("search", { query: iso }, null),
      isoInline: await run("query_execute", query(iso), null),
      inline: await run("query_execute", query("abc😀"), null),
      rows: await run("query_execute", query([["abc\ud83d\ude00\\ud800"]]), null),
      convert: files || connection ? await run("project_convert", { status: new String("Accepted") }) : undefined,
      boxedArgs: files || connection ? await run("project_init", Object(1n)) : undefined,
      unavailable: files || connection ? await run("project_convert", dates.date) : undefined,
      init: files || connection
        ? await run("project_init", { template: () => 1, limit: new Number(1), text: "\ud800" })
        : undefined,
    };
  } finally {
    client.close?.();
  }
}

describe("the Node and browser hosts answer as CLI direct mode", { timeout: 1_800_000 }, () => {
  const corpus = fixture("corpus");
  const legacy = fixture("legacy");
  const roots = {};
  let server;
  let other;
  let listener;
  let browser;
  const pages = [];
  /** The Node library installed twice: without `mara`, and with a copy of its own. */
  const node = once(async () => ({
    embedded: install(emptyDir("embedded"), { binary: false }),
    through: install(emptyDir("daemon")),
  }));

  /** A page of `on`, a server of the test, in Chromium, which loads the browser package. */
  const open = async (on) => {
    browser ??= await launchBrowser();
    const page = await openPage(browser, on);
    pages.push(page);
    return page;
  };
  const page = once(() => open(server));
  const url = () => `http://127.0.0.1:${listener.port}`;

  /**
   * The listening daemon, of the build's `mara`, outside every project, for the first server's
   * pages: started by the first browser case that needs it.
   */
  const listening = once(async () => {
    listener = daemon(maraBin, [
      "start",
      "--http",
      "--allow-origin",
      server.url,
      "--allow-project",
      roots.http,
      "--allow-project",
      roots.legacy,
      "--allow-project",
      roots.args,
    ]);
    assert.equal(typeof listener.token, "string", JSON.stringify(listener));
    return listener;
  });

  before(async () => {
    roots.direct = copy(corpus.root);
    roots.embedded = copy(corpus.root);
    roots.daemon = copy(corpus.root);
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
    server = await startServer();
    other = await startServer();
  });

  after(async () => {
    for (const page of pages) {
      await page.close();
    }
    await browser?.close();
    await server?.close();
    await other?.close();
    const binaries = [maraBin];
    try {
      const { through } = await node();
      chmodSync(through.mara, 0o755);
      binaries.push(through.mara);
    } catch {
      // No installation: its daemon never ran.
    }
    await stopDaemons(binaries);
  });

  test("a page of another origin is refused, and one of the allowed origin is served", async () => {
    await listening();
    // Chromium case: the second page first, then the first.
    const second = await open(other);
    assert.deepEqual(await second.harness("connect", url(), listener.token, roots.http), {});
    const refused = await second.harness("daemonRun", "item_list", { limit: 3 });
    assert.equal(refused.error?.name, "TypeError", JSON.stringify(refused));
    assert.deepEqual(status(maraBin).sessions, [], "a refused request opened a session");

    const first = await page();
    assert.deepEqual(await first.harness("connect", url(), listener.token, roots.http), {});
    const served = await first.harness("daemonRun", "item_list", { limit: 3 });
    assert.deepEqual(served, { result: cli(roots.http, "item_list", { limit: 3 }).json });
  });

  test("each document operation gives the CLI result and files on all four hosts", async () => {
    requireSouffle();
    await listening();
    const browserPage = await page();
    const httpPid = status(maraBin).pid;
    assert.deepEqual(await browserPage.harness("connect", url(), listener.token, roots.http), {});
    const supplied = filesOf(roots.direct);
    assert.deepEqual(await browserPage.harness("create", encode(supplied)), {});
    // The Rust operation table rejects unavailable operations before checking arguments.
    for (const name of Object.keys(browserTools)) {
      const { error } = await browserPage.harness("run", name, [1], { debugStats: true });
      assert.equal(error?.code, served(name) ? "invalid-argument" : "unavailable-operation", name);
      assert.deepEqual(error.stats, NO_WORK, name);
    }

    const { embedded, through } = await node();
    daemon(through.mara, ["start"]);
    // The session of the daemon client's copy, opened by a CLI read of the package.
    const opened = spawnSync(through.mara, ["--format", "json", "item", "list", "--limit", "1"], {
      cwd: roots.daemon,
      env: clientEnv(),
      encoding: "utf8",
    });
    assert.equal(opened.status, 0, opened.stderr);
    await waitFor("the daemon's session", () =>
      status(through.mara).sessions.includes(roots.daemon) ? true : undefined,
    );
    const pid = status(through.mara).pid;
    const embeddedClient = startClient(embedded, {
      options: { project: roots.embedded, noDaemon: true },
      env: clientEnv({ PATH: pathWithoutMara() }),
    });
    const daemonClient = startClient(through, { options: { project: roots.daemon } });
    try {
      const { mtimeMs, size } = statSync(through.mara);
      const lockstep = new Lockstep(roots.direct, [
        diskHost("embedded", roots.embedded, (name, args) => embeddedClient.run(name, args)),
        diskHost("through the daemon", roots.daemon, (name, args) => daemonClient.run(name, args), {
          served: servedBy(through.mara, pid, { nonExecutable: true }),
        }),
        diskHost("Chromium through the daemon", roots.http, (name, args) => browserPage.harness("daemonRun", name, args), {
          served: servedBy(maraBin, httpPid),
        }),
        workspaceHost("browser workspace", browserPage, supplied),
      ]);
      await agentWork(lockstep);
      checkPrintedTypes(lockstep.printed);

      const tools = toolList(roots.direct).map((tool) => tool.name);
      const documentOperations = tools.filter(served);
      assert.deepEqual([...lockstep.sent].sort(), documentOperations.sort(), "the operations sent");

      // Every operation with an undeclared option: rejected before it runs.
      for (const name of tools) {
        for (const client of [embeddedClient, daemonClient]) {
          const before = status(through.mara).served;
          const answer = await client.run(name, { undeclared: "x" });
          assert.equal(answer.promised, true, name);
          assert.equal(answer.error?.code, "invalid-argument", `${name}: ${JSON.stringify(answer)}`);
          assert.equal(answer.error.maraError, true, name);
          assert.equal(status(through.mara).served, before, `${name}: the daemon ran it`);
        }
      }
      const unchangedBinary = statSync(through.mara);
      assert.deepEqual([unchangedBinary.mtimeMs, unchangedBinary.size], [mtimeMs, size]);
    } finally {
      chmodSync(through.mara, 0o755);
      await embeddedClient.close();
      await daemonClient.close();
    }
    assert.equal(status(through.mara).pid, pid, "the package's daemon is the one that served");
    assert.ok(daemonsOfTest().includes(pid));
  });

  for (const host of ["Node", "Workspace", "DaemonClient"]) {
    test(`${host} handles JavaScript arguments and options`, async () => {
      const original = filesOf(roots.args);
      let calls;
      if (host === "Node") {
        const { embedded } = await node();
        calls = await clientCalls({ library: join(embedded.dir, "library.mjs"), project: roots.args });
      } else {
        const browserPage = await page();
        const library = "/package/index.js";
        if (host === "Workspace") {
          calls = await browserPage.page.evaluate(clientCalls, { library, files: encode(original) });
        } else {
          await listening();
          const before = status(maraBin).served;
          const start = browserPage.requests.length;
          const connection = { url: url(), token: listener.token, project: roots.args };
          calls = await browserPage.page.evaluate(clientCalls, { library, connection });
          const sent = browserPage.requests.slice(start).filter((request) => request === url() + "/operation");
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

  function checkPrintedTypes(printed) {
    // Only the declarations: an installation without the native package's files would do.
    const dir = emptyDir("printed");
    const { dispatcher } = install(dir, { binary: false, addon: false });
    assert.ok(dispatcher);
    writeFileSync(join(dir, "package.json"), JSON.stringify({ type: "module" }));
    writeFileSync(join(dir, "printed.ts"), printedModule(printed));
    const checked = spawnSync(
      process.execPath,
      [process.env.MARA_TSC, "--strict", "--noEmit", "--module", "nodenext", "--moduleResolution", "nodenext", "--target", "es2023", "printed.ts"],
      { cwd: dir, encoding: "utf8" },
    );
    assert.equal(`${checked.stdout}${checked.stderr}`, "");
    assert.equal(checked.status, 0);
  }

  test("the browser's daemon client declares the parameters of mara mcp's tools", () => {
    const kinds = { string: "string", integer: "integer" };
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
      // Required: the positional arguments, then the required options.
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
    const supplied = fixture("grammars");
    const control = copy(supplied.root);
    mkdirSync(join(control, ".mara/rules"), { recursive: true });
    writeFileSync(join(control, ".mara/rules/code.dl"), CODE_PROGRAM);
    writeFileSync(join(control, ".mara/config.toml"), supplied.files.get(".mara/config.toml") + CODE_ENTRIES);
    for (const [installation, noDaemon] of [
      [embedded, true],
      [through, false],
    ]) {
      const client = startClient(installation, { options: { project: copy(control), noDaemon } });
      try {
        for (const name of ["implemented", "complete"]) {
          const expected = cli(control, "query_execute", { name }).json;
          assert.deepEqual(expected.rows, []);
          assert.ok(expected.diagnostics.some((d) => d.code === "unavailable-grammar"));
          const answer = await client.run("query_execute", { name });
          assert.deepEqual(answer.result, expected);
        }
      } finally {
        await client.close();
      }
    }
  });

  test("the Node library refuses edits when pinned grammars are missing", async () => {
    const { embedded, through } = await node();
    const supplied = fixture("grammars");
    const control = copy(supplied.root);
    for (const [installation, noDaemon] of [
      [embedded, true],
      [through, false],
    ]) {
      const root = copy(supplied.root);
      const client = startClient(installation, { options: { project: root, noDaemon } });
      try {
        for (const [name, args] of [
          ["item_rename", { "id-or-mid": "REQ-LOGIN", "new-id": "REQ-SIGN-IN" }],
          ["item_delete", { item: "REQ-INLINE" }],
        ]) {
          const expected = cli(control, name, args);
          assert.equal(expected.json.error?.code, "unavailable-grammar");
          const answer = await client.run(name, args);
          assert.deepEqual(answer.error?.reply, expected.json);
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
    ]) {
      const daemons = daemonsOfTest();
      for (const [name, source] of [
        ["project_init", null],
        ["project_convert", legacy.root],
      ]) {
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
    await listening();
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
    ]) {
      assert.deepEqual(await browserPage.harness("connect", url(), listener.token, root), {});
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
    await listening();
    const browserPage = await page();
    assert.deepEqual(await browserPage.harness("connect", url(), listener.token, roots.legacy), {});
    const before = status(maraBin).served;
    const undeclared = await browserPage.harness("daemonRun", "item_list", { undeclared: 1 }, { debugStats: true });
    assert.equal(undeclared.error?.code, "invalid-argument", JSON.stringify(undeclared));
    assert.deepEqual(undeclared.error.stats, NO_WORK);
    // A value that the listener refuses, as `mara mcp` refuses it.
    const value = await browserPage.harness("daemonRun", "item_list", { limit: 0 }, { debugStats: true });
    assert.equal(value.error?.code, "invalid-argument", JSON.stringify(value));
    assert.equal(value.error.message, mcpDirect(roots.legacy, "item_list", { limit: 0 }).json.error.message);
    assert.deepEqual(value.error.stats, NO_WORK);
    // A refusal of the listener: another token.
    assert.deepEqual(await browserPage.harness("connect", url(), "0".repeat(64), roots.legacy), {});
    const token = await browserPage.harness("daemonRun", "item_list", {}, { debugStats: true });
    assert.equal(token.error?.code, "refused", JSON.stringify(token));
    assert.deepEqual(token.error.stats, NO_WORK);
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
      const document = [...filesOf(root).keys()].find((path) => path.endsWith(".mara.md"));
      const read = { node: document };
      const first = await client.run("get", read);
      assert.deepEqual(first.result, cli(expectedRoot, "get", read).json);
      const edited = Buffer.concat([filesOf(root).get(document), Buffer.from("\nAn edited line.\n")]);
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
