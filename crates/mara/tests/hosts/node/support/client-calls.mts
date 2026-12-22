// The calls of one client with arguments that JSON cannot carry. Node loads this module itself, not
// through Vite, which would rewrite `import(library)`: the function runs as it is written in the
// test's process, where it imports the installed library, and in the page, to which Playwright sends
// its source.

import type { Arguments, Json } from "./hosts.ts";

/** The client's library, with a project on disk, the files of a workspace or a daemon's address. */
export interface ClientCalls {
  library: string;
  project?: string;
  files?: { path: string; contents: string }[];
  connection?: { url: string; token: string; project: string };
}

// Build these arguments in the caller's realm. JSON IPC would drop the function and undefined.
export async function clientCalls({ library, project, files, connection }: ClientCalls) {
  const api = await import(library);
  let client: Json;
  if (files) {
    client = await api.createWorkspace(
      files.map(({ path, contents }) => ({ path, contents: Uint8Array.fromBase64(contents) })),
    );
  } else if (connection) {
    client = api.connectDaemon(connection);
  } else {
    client = api.createClient({ project, noDaemon: true });
  }
  const run = async (name: Json, args: Json, options: Json = { debugStats: true }) => {
    const promise = client.run(name, args, options);
    try {
      return await promise;
    } catch (caught) {
      const error = caught as Json;
      return {
        maraError: error instanceof api.MaraError,
        code: error.code,
        reply: error.reply,
        hasStats: Object.hasOwn(error, "stats"),
        stats: error.stats,
      };
    }
  };
  const cycle: Json[] = [];
  cycle.push(cycle);
  const query = (candidate: Json) => ({
    __proto__: null,
    name: "verification-status",
    limit: 1,
    input: { __proto__: null, candidate, verification_result: [] },
  });
  try {
    const refusals: { debugStats?: boolean; rejected: Record<string, Json> }[] = [];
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
    const rejected: Arguments = {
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
