// The messages that `dev verify mcp` sends to both servers.

const VERSION = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES = "io.modelcontextprotocol/clientCapabilities";
export const VERSIONS = ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25", "2026-07-28"];

/** A message as its line. Bytes that are no UTF-8 are given as a buffer. */
export const ended = (message) => Buffer.concat([Buffer.from(line(message)), Buffer.from("\n")]);
export const line = (message) =>
  typeof message === "string" || Buffer.isBuffer(message) ? message : JSON.stringify(message);
export const request = (id, method, params) => ({ jsonrpc: "2.0", id, method, params });
const client = { name: "check", version: "1" };
export const initialize = (protocolVersion, id = 0) =>
  request(id, "initialize", { protocolVersion, capabilities: {}, clientInfo: client });
export const meta = (version, capabilities = {}) => ({
  [VERSION]: version,
  [CAPABILITIES]: capabilities,
});
/** A call that the check of its arguments refuses, so that both servers answer the same. */
export const refused = (id, args, extra) =>
  request(id, "tools/call", { name: "get", arguments: args, ...extra });
/** A call that the probe answers. */
export const call = (id, args, extra) =>
  request(id, "tools/call", { name: "schema_list", arguments: args, ...extra });
export const cancel = (requestId, reason) => ({
  jsonrpc: "2.0",
  method: "notifications/cancelled",
  params: { requestId, reason },
});

/** Requests whose forms the typed readers of rmcp accept, and values that can take a field's place. */
// prettier-ignore
const ODD = [
  null,
  true,
  0,
  -1,
  1.5,
  "",
  "x",
  [],
  [null],
  [{}],
  {},
  { a: 1 },
  { a: {} },
  { a: "b" },
];
// prettier-ignore
const FORMS = [
  [
    "initialize",
    {
      protocolVersion: "2025-11-25",
      capabilities: {
        experimental: { a: {} },
        extensions: { a: {} },
        roots: { listChanged: true },
        sampling: { tools: {}, context: {} },
        elicitation: { form: { schemaValidation: true }, url: {} },
      },
      clientInfo: {
        name: "c",
        title: "t",
        version: "1",
        description: "d",
        icons: [{ src: "s", mimeType: "m", sizes: ["1x1"], theme: "dark" }],
        websiteUrl: "w",
      },
    },
  ],
  [
    "tools/call",
    {
      name: "get",
      arguments: {},
      inputResponses: {},
      requestState: "s",
      _meta: { progressToken: 1 },
    },
  ],
  [
    "completion/complete",
    {
      ref: { type: "ref/prompt", name: "p", title: "t" },
      argument: { name: "a", value: "v" },
      context: { arguments: { a: "b" } },
    },
  ],
  [
    "completion/complete",
    { ref: { type: "ref/resource", uri: "u" }, argument: { name: "a", value: "v" } },
  ],
  ["tools/list", { cursor: "c", _meta: {} }],
  [
    "prompts/list",
    { _meta: meta("2026-07-28", { roots: { listChanged: true }, elicitation: { form: {} } }) },
  ],
  ["server/discover", { _meta: meta("2026-07-28") }],
];

/** Other encodings that serde may accept: a variant as an object, by its number or in a list. */
// prettier-ignore
const ENCODINGS = [
  ...[
    '{"light":null}',
    '{"dark":{}}',
    '{"light":1}',
    '{"light":[]}',
    '{"light":null,"dark":null}',
    "0",
  ].map((theme) => [
    "initialize",
    `{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"c","version":"1","icons":[{"src":"s","theme":${theme}}]}}`,
  ]),
  ...[
    '[0,"u"]',
    '[1,"p",null]',
    '[1,"p"]',
    '["ref/prompt","p",null,1]',
    '{"type":1,"name":"p"}',
    '{"type":0,"name":"p"}',
    '{"type":2,"uri":"u"}',
    '{"type":1.0,"name":"p"}',
    '{"type":-0,"uri":"u"}',
    '{"type":"ref/prompt","name":"p","uri":"u","uri":"u"}',
    '{"type":"ref/prompt","type":"ref/prompt","name":"p"}',
    '{"type":"ref/resource","uri":"u","name":1}',
  ].map((ref) => ["completion/complete", `{"ref":${ref},"argument":{"name":"a","value":"v"}}`]),
];

/** Every document that differs from `value` in one place: another value, a list, or a field twice. */
function* variants(value) {
  for (const other of ODD) yield JSON.stringify(other);
  if (Array.isArray(value)) {
    for (const [index, item] of value.entries())
      for (const inner of variants(item))
        yield `[${value.map((each, at) => (at === index ? inner : JSON.stringify(each))).join()}]`;
  } else if (value && typeof value === "object") {
    const fields = Object.entries(value).map(([key, item]) => [
      JSON.stringify(key),
      JSON.stringify(item),
    ]);
    const object = (list) => `{${list.map(([key, text]) => `${key}:${text}`).join()}}`;
    yield `[${fields.map(([, text]) => text).join()}]`;
    yield object([...fields, ['"other"', "1"]]);
    for (const [index, [key, text]] of fields.entries()) {
      yield object(fields.filter((_, at) => at !== index));
      yield object([...fields, [key, text]]);
      for (const inner of variants(Object.values(value)[index]))
        yield object(fields.map((field, at) => (at === index ? [key, inner] : field)));
    }
  }
}

// prettier-ignore
const envelopes = [
  ...[
    "null",
    "0",
    "1.0",
    "-0",
    "-0.0",
    "1e2",
    "1.5",
    "true",
    "[]",
    "{}",
    '""',
    '"a\\u0000\\b\\f\\u007f\\ud83d\\ude00/"',
    "9223372036854775807",
    "9223372036854775808",
    "-9223372036854775808",
    "-9223372036854775809",
    "9007199254740991.0",
    "9007199254740992.0",
    "1e400",
  ].map((id) => `{"jsonrpc":"2.0","id":${id},"method":"ping"}`),
  ...[
    "",
    ',"params":null',
    ',"params":{}',
    ',"params":[]',
    ',"params":1',
    ',"params":{"_meta":null}',
    ',"params":{"_meta":[]}',
    ',"params":{"_meta":{},"_meta":{}}',
    ',"params":{},"params":{}',
    ',"result":{}',
    ',"error":{}',
    ',"other":1,"other":2',
  ].flatMap((rest) =>
    ["ping", "tools/list", "resources/list", "resources/templates/list", "no/such"].map(
      (method) => `{"jsonrpc":"2.0","id":7,"method":"${method}"${rest}}`,
    ),
  ),
  ...["", ',"params":[]', ',"params":{}', ',"id":null'].flatMap((rest) =>
    [
      "ping",
      "tools/list",
      "textDocument/didOpen",
      "notifications/initialized",
      "notifications/cancelled",
      "notifications/none",
      "tasks/list",
      "roots/list",
    ].map((method) => `{"jsonrpc":"2.0","method":"${method}"${rest}}`),
  ),
  ..."prompts/get resources/read resources/subscribe resources/unsubscribe logging/setLevel tasks/get tasks/list tasks/cancel tasks/result subscriptions/listen elicitation/create sampling/createMessage roots/list"
    .split(" ")
    .flatMap((method) => [
      request(8, method),
      request(8, method, { name: "n", uri: "file:///u", level: "info", taskId: "t" }),
    ]),
  ...[
    '"id":1,"result":{}',
    '"id":null,"result":{}',
    '"result":{}',
    '"id":1,"result":null',
    '"id":1,"error":{"code":1,"message":"m"}',
    '"error":{"code":1,"message":"m"}',
    '"id":null,"error":{"code":1,"message":"m","data":1}',
    '"id":1,"error":{"code":2147483648,"message":"m"}',
    '"id":1,"error":{"code":1}',
    '"id":1,"error":[1,"m",null]',
    '"id":1,"error":{"code":-0,"message":"m"}',
    '"id":1,"error":{"code":1.0,"message":"m"}',
    '"id":1,"error":{"code":1,"code":1,"message":"m"}',
    '"id":1.5,"error":{"code":1,"message":"m"}',
    '"id":1,"result":{},"error":{"code":1,"message":"m"}',
    '"id":1',
    '"id":1,"method":1',
    '"id":1,"id":1,"method":"ping"',
    '"id":1,"method":"ping","method":"ping"',
  ].map((rest) => `{"jsonrpc":"2.0",${rest}}`),
  "",
  " ",
  "\r",
  "{",
  "}",
  "nul",
  "null",
  "1",
  "[]",
  "[1",
  "1 2",
  '{"jsonrpc":"2.0","id":1,"method":"ping"} {',
  '{"jsonrpc":"2.0","id":1,"method":"ping"}\r',
  ' \t{"jsonrpc":"2.0","id":1,"method":"ping"} ',
  '\ufeff{"jsonrpc":"2.0","id":1,"method":"ping"}',
  '[{"jsonrpc":"2.0","id":1,"method":"ping"}]',
  '{"id":1,"method":"ping"}',
  '{"jsonrpc":2,"id":1,"method":"ping"}',
  '{"jsonrpc":"2.0","jsonrpc":"2.0","id":1,"method":"ping"}',
  '{"\\u006asonrpc":"2.0","id":1,"m\\u0065thod":"pi\\u006eg"}',
  '{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":"\\ud800"}}',
  `{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":${"[".repeat(120)}${"]".repeat(120)}}}`,
  `{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":${"[".repeat(130)}${"]".repeat(130)}}}`,
];

/** Sessions for both servers: a name and the lines to send. */
export function sessions() {
  const found = {};
  for (const version of [...VERSIONS, "1999-01-01", ""])
    found[`version/${version || "empty"}`] = [
      initialize(version),
      { jsonrpc: "2.0", method: "notifications/initialized" },
      request(1, "tools/list"),
      refused(2, {}),
      refused(3, { fail: 1 }),
      request(4, "tools/call", { name: "none" }),
    ];
  for (const version of [...VERSIONS, "2099-01-01"])
    found[`inline/${version}`] = [
      ...["server/discover", "tools/list", "prompts/list", "ping", "none"].map((method, id) =>
        request(id, method, { _meta: meta(version) }),
      ),
      refused(9, {}, { _meta: meta(version) }),
      request(10, "prompts/list"),
      request(11, "prompts/list", { _meta: meta("2025-11-25") }),
      request(12, "completion/complete", { ...FORMS[3][1], _meta: meta(version) }),
      initialize("2025-06-18"),
      request(13, "prompts/list"),
    ];
  const opened = [initialize("2025-11-25")];
  found.metadata = [
    ...opened,
    ...[...VERSIONS, "2099-01-01", 1].flatMap((version, index) =>
      ["ping", "prompts/list", "server/discover", "none"].flatMap((method, at) => [
        request(index * 100 + at, method, { _meta: meta(version) }),
        request(index * 100 + at + 50, method, { _meta: { [VERSION]: version } }),
      ]),
    ),
  ];
  for (const [name, message] of Object.entries({
    notification: { jsonrpc: "2.0", method: "notifications/initialized" },
    cancellation: cancel(1),
    foreign: '{"jsonrpc":"2.0","method":"textDocument/didOpen"}',
    result: '{"jsonrpc":"2.0","id":1,"result":{}}',
    error: '{"jsonrpc":"2.0","error":{"code":1,"message":"m"}}',
  }))
    found[`first/${name}`] = [message, ...opened];
  found["first/none"] = [];
  // Only requests: anything else that is a message would end these sessions.
  found["first/requests"] = [
    ...envelopes.filter((each) => /"id".*"method":"[a-z]+\/?[a-zA-Z]*"/.test(line(each))),
    ...opened,
  ];
  for (let at = 0; at < envelopes.length; at += 40)
    found[`envelopes/${at}`] = [...opened, ...envelopes.slice(at, at + 40)];
  for (const [form, [method, params]] of FORMS.entries()) {
    const texts = [...new Set(variants(params))];
    // In a session that is open, the Rust server takes over an unknown version that a client asks for
    // (see `rust/`), so these begin sessions of their own, where both servers agree.
    const unknown = texts.filter((text) => text.includes('"protocolVersion":"x"'));
    for (const [index, text] of unknown.entries())
      found[`forms/${form}-${method}/unknown version ${index}`] = [
        `{"jsonrpc":"2.0","id":0,"method":"${method}","params":${text}}`,
        request(1, "tools/list"),
      ];
    const lines = texts
      .filter((text) => !unknown.includes(text))
      .map((text, id) => `{"jsonrpc":"2.0","id":${id},"method":"${method}","params":${text}}`);
    for (let at = 0; at < lines.length; at += 80)
      found[`forms/${form}-${method}/${at}`] = [
        ...(method === "initialize" ? [] : opened),
        ...lines.slice(at, at + 80),
      ];
  }
  found["forms/encodings"] = [
    ...opened,
    ...ENCODINGS.map(
      ([method, params], id) =>
        `{"jsonrpc":"2.0","id":${id},"method":"${method}","params":${params}}`,
    ),
  ];
  const cancels = [...new Set(variants({ requestId: 1, reason: "r" }))].map(
    (text) => `{"jsonrpc":"2.0","method":"notifications/cancelled","params":${text}}`,
  );
  found["forms/cancelled"] = [...opened, ...cancels];
  const limit = 16 * 1024 * 1024;
  const sized = (id, bytes) => {
    const [head, tail] = [`{"jsonrpc":"2.0","id":${id},"method":"ping","params":{"a":"`, '"}}'];
    return head + "a".repeat(bytes - head.length - tail.length) + tail;
  };
  const cut = (hex) =>
    Buffer.concat([
      Buffer.from('{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":"'),
      Buffer.from(hex, "hex"),
      Buffer.from('"}}'),
    ]);
  // Stray, cut off, overlong, a surrogate, above the last character, and whole ones.
  found["bytes/text"] = [
    ...opened,
    ...[
      "ff",
      "80",
      "c3",
      "e282",
      "c080",
      "eda080",
      "f4908080",
      "c3a9",
      "f09f9880",
      "00",
      "09",
      "7f",
    ].map(cut),
  ];
  found["bytes/elsewhere"] = [
    ...opened,
    Buffer.of(0xff),
    Buffer.from("fffe7b007d00", "hex"),
    Buffer.concat([Buffer.from(line(request(1, "ping"))), Buffer.of(0xff)]),
    Buffer.from('{"jsonrpc":"2.0","id":"\xe9","method":"ping"}', "latin1"),
    Buffer.from('{"jsonrpc":"2.0","id":1,"method":"p\xffng"}', "latin1"),
    Buffer.of(0),
  ];
  const plain = [
    ...opened,
    "",
    request(1, "ping"),
    "  ",
    refused(2, {}),
    request(3, "tools/list"),
    "{",
    request(4, "none"),
    cancel(9),
    request("5", "prompts/list"),
    refused(6, { a: 1 }),
  ];
  found["lines/ending in CRLF"] = plain.map((each) => `${line(each)}\r`);
  found["lines/blank"] = plain.flatMap((each) => ["", "\r", " ", "\t", each]);
  // An ID that was answered may come again, and one that waits for nothing may be cancelled.
  found["lines/repeated"] = [
    ...opened,
    ...opened,
    request(1, "ping"),
    request(1, "ping"),
    cancel(1),
    cancel(1),
    request(1, "tools/list"),
    cancel("none"),
    refused(1, {}),
    refused(1, {}),
  ];
  for (const way of ["joined", "fragmented"]) {
    found[`${way}/session`] = plain;
    found[`${way}/CRLF`] = plain.map((each) => `${line(each)}\r`);
    // Requests at once with one ID share an answer in Rust, by chance of its scheduler. The first
    // has the ID 0, which some of these write in another way.
    found[`${way}/envelopes`] = [
      ...opened,
      ...envelopes
        .map(line)
        .filter((each) => !/"id":-?0(\.0)?,/.test(each))
        .map((each, index) => each.replaceAll(/"id":[178](?=[,}])/g, `"id":${1000 + index}`)),
    ];
    found[`${way}/none`] = [];
  }
  found["limit/line"] = [
    ...opened,
    sized(1, limit - 1),
    sized(2, limit),
    sized(3, limit + 100_000),
  ];
  return found;
}
