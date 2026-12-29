// The inputs of reference/cli.mjs. A case names the files of a project and the steps to run in it.
// It holds no expected values: those come from the pinned release.
//
// A case ID stays with its input. Give a changed input a new ID.

import fs from "node:fs";
import path from "node:path";

/** Stands for the files of the release's own commit. The steps of such a case only read. */
export const SELF = Symbol("self");

/** That commit. */
export const SELF_COMMIT = "488c3240daaf0b684260dee74f3613bbea11c201";

const fixtures = path.resolve(import.meta.dirname, "../crates/mara/tests/fixtures/results");
const template = path.resolve(import.meta.dirname, "../crates/mara/templates/lean");

const run = (...args) => ({ args });
const json = (...args) => ({ args: ["--format", "json", ...args] });
const mcp = (...messages) => ({ mcp: messages });
const test = (id, files, ...steps) => ({ id, files, steps });
export const mid = (n) => `01M7D8DZ2663WP3A03${n.toString(16).toUpperCase().padStart(8, "0")}`;
const anchor = (n) => `<a id="${mid(n)}"></a>`;

/** Every file below `directory`, by its path from there, below `prefix`. */
function tree(directory, prefix = "") {
  return Object.fromEntries(
    fs
      .readdirSync(directory, { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => path.join(entry.parentPath, entry.name))
      .sort()
      .map((file) => [prefix + path.relative(directory, file), fs.readFileSync(file)]),
  );
}

const CONFIG = `format_version = 1
schema = ".mara/schema.toml"

[documents]
format_version = 1
include = ["docs/**/*.mara.md"]
`;
/** Code at the basic level, which needs no grammar. */
const CODE = `
[code]
format_version = 1

[code.languages.rust]
include = ["src/**/*.rs"]
comment_prefixes = ["//"]
`;
const SCHEMA = fs.readFileSync(path.join(template, "schema.toml"));
const EMPTY = { ".mara/config.toml": CONFIG, ".mara/schema.toml": SCHEMA };

export const item = (n, title, rows, body = "Text.") =>
  `${anchor(n)}\n\n## ${title}\n\n| Type | ${rows[0]} |\n| --- | --- |\n${rows
    .slice(1)
    .map((row) => `| ${row} |\n`)
    .join("")}\n${body}\n`;

/** Every type and relation, mentions, code markers, Unicode, CRLF and an ignored file. */
const PROJECT = {
  ...EMPTY,
  ".mara/config.toml": CONFIG + CODE,
  ".gitignore": "docs/ignored/\n",
  "docs/index.mara.md": `# Product

Narrative that names [GOAL-FAST](#${mid(1)}) and [the login](sub/login.mara.md#${mid(2)}).

---

${item(1, "Answers are fast", ["Goal", "ID | GOAL-FAST", "Status | Accepted"], "Users never wait.")}
---

${item(5, "Slow disk", ["Risk", "ID | RISK-DISK", "Status | Accepted", "Kind | Operational", `Threatens | [GOAL-FAST](#${mid(1)})`], "A slow disk delays an answer.")}
---

## Notes

Narrative after an item, with \`code\` and a [link](https://example.com/?q=1).
`,
  "docs/sub/login.mara.md": `# Login

---

${item(2, "Sign in with a passkey", ["Requirement", "ID | REQ-LOGIN", "Status | Accepted", "Enforcement | Behavioral", `Contributes to | [GOAL-FAST](../index.mara.md#${mid(1)})`], "Users sign in with a passkey.\n\n```rust\n// @mara verifies REQ-NOT-A-MARKER\n---\n```\n\n- a list\n  - nested, naming [REQ-ÜNÏ](#${mid(3)})")}
---

${item(3, "Ünïcode 日本語 \\| pipe", ["Requirement", "ID | REQ-UNICODE", "Status | Draft", `Derives from | [REQ-LOGIN](#${mid(2)})`], "Wörter, 日本語 and an emoji 🦀.")}
---

${item(4, "Use WebAuthn", ["Decision", "ID | ADR-WEBAUTHN", "Status | Accepted", `Justifies | [REQ-LOGIN](#${mid(2)})`, `Accepts | [RISK-DISK](../index.mara.md#${mid(5)})`], "Because of **phishing**.")}`,
  "docs/crlf.mara.md":
    `# Windows\n\n---\n\n${item(6, "Lines end with CRLF", ["Requirement", "ID | REQ-CRLF", "Status | Draft"])}`.replaceAll(
      "\n",
      "\r\n",
    ),
  "docs/ignored/x.mara.md": "never read\n",
  "docs/notes.md": "No document.\n",
  "src/login.rs":
    "// @mara implements REQ-LOGIN\nfn login() {}\n\n#[test]\n// @mara verifies REQ-LOGIN\nfn logs_in() {}\n",
};
/** The project with the rules, queries, views and gate of the lean template. */
const LEAN = {
  ...PROJECT,
  ...tree(template, ".mara/"),
  ".mara/config.toml": fs.readFileSync(path.join(template, "config.toml"), "utf8") + CODE,
};
const RESULTS = [["run", "now", "logs_in", 1, "pass", "src/login.rs", 0, "", "logs_in"]];
/** The grammar of Rust, as the configuration of the release pins it. */
export const LEAN_RUST = {
  ...LEAN,
  "cases.json": JSON.stringify(RESULTS),
  ".mara/config.toml": `${LEAN[".mara/config.toml"]}grammar = { version = "0.24.2", checksum = "blake3:f03b54d5fcef88042d4645c2820c4a4bedbd4edaed2e01ad85e67b325c2d7149" }
tests = { commit = "3238eb12e14ee90dadc5549333728cc2b1ec1558", checksum = "blake3:a46bee31d5c205104d46b25e3629d2611afa554e496b21d7f033453e049ed51e" }
`,
};
LEAN["cases.json"] = LEAN_RUST["cases.json"];
/** The subject and the inputs of the gate `tests-passed`. */
const GATE = (subject) => [
  "--id",
  subject,
  "--input",
  "candidate=now",
  "--input",
  "test_case=@cases.json",
  "--complete",
  "test_case",
];
const document = (text, more = {}) => ({ ...EMPTY, "docs/a.mara.md": text, ...more });

const all = [mid(1), mid(2), mid(3), mid(4), mid(5), mid(6)];
/** One problem of a document or the project for each case. */
const PROBLEMS = {
  "lowercase-mid": item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"]).replace(
    mid(1),
    mid(1).toLowerCase(),
  ),
  "no-anchor":
    "# A\n\n## B\n\n| Type | Goal |\n| --- | --- |\n| ID | GOAL-B |\n| Status | Draft |\n\nx\n",
  "merged-anchor": `Text ${anchor(1)}\n## B\n\n| Type | Goal |\n| --- | --- |\n| ID | GOAL-B |\n| Status | Draft |\n\nx\n`,
  "missing-separator": `# T\n\n${item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"])}\n${item(2, "B", ["Goal", "ID | GOAL-B", "Status | Draft"])}`,
  "setext-heading": item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"]).replace(
    "## A",
    "A\n---",
  ),
  "empty-body": item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"], ""),
  "undeclared-type": item(1, "A", ["Need", "ID | NEED-A", "Status | Draft"]),
  "missing-rows": item(1, "A", ["Goal"]),
  "repeated-and-undeclared-keys": item(1, "A", [
    "Goal",
    "ID | GOAL-A",
    "ID | GOAL-B",
    "Status | Draft",
    "Status | Draft",
    "Owner | me",
  ]),
  "invalid-values": item(1, "A", [
    "Requirement",
    "ID | goal a",
    "Status | Done",
    "Enforcement | Maybe",
  ]),
  "malformed-rows":
    item(
      1,
      "A",
      ["Goal", "ID | GOAL-A", "Status | Draft", "Key | ", "One | two | three"],
      "",
    ).trimEnd() + "\nright after\n",
  duplicates: `${item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"])}\n---\n\n${item(1, "B", ["Goal", "ID | GOAL-A", "Status | Draft"])}`,
  "bare-ids": `${item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"])}\n---\n\n${item(2, "B", ["Requirement", "ID | REQ-B", "Status | Draft", "Contributes to | GOAL-A", "Derives from | REQ-NONE"])}`,
  "stale-and-broken-links": `${item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"])}\n---\n\n${item(2, "B", ["Requirement", "ID | REQ-B", "Status | Draft", `Contributes to | [OLD](other.mara.md#${mid(1)})`, `Derives from | [X](#${mid(9)})`], `See [GOAL-A](gone.mara.md#${mid(1)}).`)}`,
  "disallowed-target-and-cycle": `${item(1, "A", ["Requirement", "ID | REQ-A", "Status | Draft", `Decomposes | [REQ-B](#${mid(2)})`])}\n---\n\n${item(2, "B", ["Requirement", "ID | REQ-B", "Status | Draft", `Decomposes | [REQ-A](#${mid(1)})`, `Contributes to | [REQ-A](#${mid(1)})`])}`,
  "front-matter": `---\ntitle: x\n---\n\n${item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"])}`,
  "front-matter-with-anchor": `---\n${anchor(1)}\n---\n\n# T\n`,
  "html-and-fences": `<script>\n---\n</SCRIPT>\n\n---\n\n~~~\n---\n${item(1, "A", ["Goal", "ID | GOAL-A", "Status | Draft"])}`,
};

/** A generator of numbers in [0, 1), by Tommy Ettinger's mulberry32. */
function random(seed) {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * A document of items between pieces of Markdown that decide where a block, an item or a link
 * starts and ends. A port brings a Markdown parser of its own, which these compare.
 */
function markdown(seed) {
  const next = random(seed);
  const pick = (from) => from[Math.floor(next() * from.length)];
  const pieces = [
    "---",
    "***",
    "_ _ _",
    "- - -",
    "===",
    "text",
    "text  ",
    "text\\",
    "    indented",
    "\tTab",
    "```",
    "~~~",
    "````md",
    "``` a`b",
    "> quote",
    "> ---",
    ">",
    "- list",
    "  - nested",
    "1. one",
    "2) two",
    "- [ ] task",
    "<div>",
    "</div>",
    "<pre>",
    "</pre>",
    "<!--",
    "-->",
    "<b>inline</b>",
    "# Heading #",
    "### Three",
    "#none",
    "| a | b |",
    "| --- | --- |",
    "| `a|b` | c\\|d |",
    "[ref]: <a b.md> 'title'",
    `[mid]: #${mid(1)}`,
    "[ref]",
    `[GOAL-1][mid]`,
    `[a](#${mid(1)})`,
    `[a](a.mara.md#${mid(2)} "t")`,
    `![i](#${mid(1)})`,
    `<#${mid(1)}>`,
    "[^1]",
    "[^1]: note",
    "\\[a](b)",
    "&#35; &amp;",
    "a\u00a0b",
    "日本 🦀",
    "`` ` ``",
    "*a **b* c**",
    '<a id="x"></a>',
    anchor(3),
    "",
    "",
    "",
    "",
    "",
  ];
  const lines = [];
  const filler = (most) => {
    for (let count = Math.floor(next() * most); count > 0; count -= 1) lines.push(pick(pieces));
  };
  if (next() < 0.15) lines.push("---", "key: value", pick(["---", "...", ""]));
  filler(6);
  for (let n = 1; n <= 2; n += 1) {
    if (next() < 0.9) lines.push("", "---", "");
    lines.push(anchor(n));
    if (next() < 0.93) lines.push("");
    lines.push(`${pick(["#", "##", "###", " ##"])} Title ${n}${pick(["", " #", " `x`", " \\#"])}`);
    if (next() < 0.93) lines.push("");
    lines.push(
      `| Type | ${pick(["Goal", "goal", " Goal "])} |`,
      pick(["| --- | --- |", "|:-|-:|"]),
    );
    lines.push(`| ID | GOAL-${n} |`, "| Status | Draft |");
    if (next() < 0.93) lines.push("");
    lines.push("Body.");
    filler(10);
  }
  return lines.join(pick(["\n", "\n", "\n", "\r\n", "\r"])) + pick(["\n", ""]);
}
const MARKDOWN = Array.from({ length: 150 }, (_, seed) => seed + 1);

const initialize = {
  method: "initialize",
  params: {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "reference", version: "0" },
  },
};
const ready = { method: "notifications/initialized", notification: true };
const call = (name, args = {}) => ({ method: "tools/call", params: { name, arguments: args } });

/** The same request on `files`, printed for people and as JSON. */
const both = (id, args, files = PROJECT) => [
  test(`${id}/human`, files, run(...args)),
  test(`${id}/json`, files, json(...args)),
];
/** The reports themselves, without the sources of their tests. */
const REPORTS = Object.fromEntries(
  Object.entries(tree(fixtures)).filter(([file]) => !file.includes("/")),
);
const LOGIN = "docs/sub/login.mara.md";

export const cases = [
  // Reads.
  ...both("usage", []),
  ...both("version", ["--version"]),
  ...both("prime", ["prime"]),
  test("prime/without-a-project", {}, run("prime")),
  ...both("validate", ["project", "validate"]),
  ...both("validate/path", ["project", "validate", "--path", LOGIN]),
  ...both("validate/item", ["item", "validate", "REQ-LOGIN"]),
  ...both("schema/validate", ["schema", "validate"]),
  ...both("schema/list", ["schema", "list"]),
  ...both("schema/type", ["schema", "get", "requirement"]),
  ...both("schema/relation", ["schema", "get", "contributes_to"]),
  ...both("item/list", ["item", "list"]),
  ...both("item/list/page", ["item", "list", "--limit", "2"]),
  ...both("item/list/filtered", [
    "item",
    "list",
    "--type",
    "requirement",
    "--field",
    "status=draft",
  ]),
  ...both("item/list/relation", ["item", "list", "--relation", "contributes_to"]),
  ...both("search/word", ["search", "passkey"]),
  ...both("search/unicode", ["search", "ünïcode 日本語"]),
  ...both("search/narrative", ["search", "narrative"]),
  ...both("search/none", ["search", "zebra"]),
  ...all.flatMap((node, index) => both(`get/item-${index + 1}`, ["get", node])),
  ...both("get/id", ["get", "ADR-WEBAUTHN"]),
  ...both("get/document", ["get", LOGIN]),
  ...both("get/line", ["get", "docs/index.mara.md:3"]),
  ...both("relations/item", ["relation", "list", "REQ-LOGIN"]),
  ...both("relations/code", ["relation", "list", "src/login.rs"]),
  ...both("relations/narrative", ["relation", "list", "docs/index.mara.md"]),

  // Refusals.
  ...both("refuse/no-project", ["project", "validate"], { "docs/a.mara.md": "x\n" }),
  ...both("refuse/unknown-operation", ["item", "eat"]),
  ...both("refuse/unknown-option", ["item", "list", "--colour", "red"]),
  ...both("refuse/missing-argument", ["get"]),
  ...both("refuse/repeated-option", ["item", "list", "--limit", "1", "--limit", "2"]),
  ...both("refuse/bad-limit", ["item", "list", "--limit", "0"]),
  ...both("refuse/bad-cursor", ["item", "list", "--cursor", "x.1"]),
  ...both("refuse/unknown-item", ["get", "REQ-NONE"]),
  ...both("refuse/unknown-type", ["item", "list", "--type", "need"]),
  ...both("refuse/unknown-entry", ["query", "execute", "none"], LEAN),
  ...both("refuse/missing-input", ["query", "view", "file-grounding"], LEAN),
  // These hold the words of the library that read TOML.
  ...both("wording/broken-config", ["project", "validate"], {
    ...PROJECT,
    ".mara/config.toml": "a = \n",
  }),
  ...both("wording/broken-schema", ["project", "validate"], {
    ...PROJECT,
    ".mara/schema.toml": "[types\n",
  }),
  ...both("refuse/unknown-config-key", ["project", "validate"], {
    ...PROJECT,
    ".mara/config.toml": `${CONFIG}colour = "red"\n`,
  }),
  ...both("refuse/newer-format", ["item", "list"], {
    ...PROJECT,
    ".mara/config.toml": CONFIG.replace("= 1", "= 2"),
  }),
  ...both("refuse/linked-document", ["project", "validate"], {
    ...PROJECT,
    "docs/link.mara.md": { link: "index.mara.md" },
  }),
  ...both("refuse/not-utf8", ["project", "validate"], {
    ...PROJECT,
    "docs/bytes.mara.md": { bytes: Buffer.from([0x23, 0x20, 0xff, 0xfe, 0x0a]) },
  }),
  ...both("nested-project", ["item", "list"], {
    ...PROJECT,
    "docs/inner/.mara/config.toml": CONFIG,
    "docs/inner/docs/a.mara.md": item(7, "Inner", ["Goal", "ID | GOAL-I", "Status | Draft"]),
  }),
  test("found-from-below", PROJECT, { args: ["item", "list"], cwd: "docs/sub" }),

  // Each problem is reported, repaired where Mara can, and reported again.
  ...Object.entries(PROBLEMS).map(([id, text]) =>
    test(
      `problem/${id}`,
      document(text),
      json("project", "validate"),
      run("project", "validate"),
      json("project", "fix"),
      json("project", "validate"),
      json("item", "list"),
    ),
  ),
  ...MARKDOWN.map((seed) =>
    test(
      `markdown/${seed}`,
      document(markdown(seed)),
      json("project", "validate"),
      json("item", "list"),
      json("get", "docs/a.mara.md"),
      json("get", mid(1)),
      json("search", "body text"),
      json("project", "fix"),
      json("item", "update", "GOAL-1", "--title", "New | #"),
      json("item", "delete", "GOAL-2"),
    ),
  ),

  // Writes. The files are compared after each step.
  ...["lean", "engineering", "empty"].map((name) =>
    test(
      `init/${name}`,
      {},
      json("project", "init", "--template", name),
      json("project", "validate"),
      run("project", "init"),
    ),
  ),
  test(
    "write/create",
    PROJECT,
    json(
      "item",
      "create",
      "requirement",
      LOGIN,
      "--title",
      "New: a | b #",
      "--field",
      "status=draft",
      "--field",
      "enforcement=structural",
      "--body",
      "Body.\n\n- list",
    ),
    run(
      "item",
      "create",
      "goal",
      "docs/new/file.mara.md",
      "--title",
      "In a new file",
      "--field",
      "status=draft",
      "--body",
      "x",
    ),
    json("project", "validate"),
  ),
  test(
    "write/create-at-line",
    PROJECT,
    json(
      "item",
      "create",
      "goal",
      "docs/crlf.mara.md",
      "--title",
      "First",
      "--field",
      "status=draft",
      "--body",
      "x\ny",
      "--line",
      "3",
    ),
  ),
  test(
    "write/create-refused",
    PROJECT,
    json(
      "item",
      "create",
      "goal",
      LOGIN,
      "--title",
      "A",
      "--field",
      "status=draft",
      "--body",
      "a\n\n---\n\nb",
    ),
    json(
      "item",
      "create",
      "goal",
      LOGIN,
      "--title",
      "日本",
      "--field",
      "status=draft",
      "--body",
      "x",
    ),
    json(
      "item",
      "create",
      "goal",
      "docs/ignored/n.mara.md",
      "--title",
      "A",
      "--field",
      "status=draft",
      "--body",
      "x",
    ),
    json(
      "item",
      "create",
      "goal",
      LOGIN,
      "--title",
      "A",
      "--id",
      "GOAL-FAST",
      "--field",
      "status=draft",
      "--body",
      "x",
    ),
    json(
      "item",
      "create",
      "goal",
      LOGIN,
      "--title",
      "A",
      "--field",
      "status=draft",
      "--body",
      "x",
      "--line",
      "9",
    ),
  ),
  test(
    "write/update",
    PROJECT,
    json(
      "item",
      "update",
      "REQ-LOGIN",
      "--title",
      "Renamed `x`",
      "--field",
      "status=draft",
      "--clear-field",
      "enforcement",
    ),
    json("item", "update", "REQ-CRLF", "--body", "One.\n\nTwo."),
    json("item", "update", "REQ-CRLF", "--field", "status=draft"),
    run("item", "update", "REQ-CRLF", "--field", "status=gone"),
  ),
  test(
    "write/relations",
    PROJECT,
    json("relation", "add", "REQ-CRLF", "contributes_to", "GOAL-FAST"),
    json("relation", "add", "REQ-CRLF", "contributes_to", "GOAL-FAST"),
    json("relation", "add", "GOAL-FAST", "contributed_to_by", "REQ-CRLF"),
    run("relation", "remove", "REQ-CRLF", "contributes_to", "GOAL-FAST"),
    run("relation", "remove", "REQ-CRLF", "contributes_to", "GOAL-FAST"),
  ),
  test(
    "write/delete",
    PROJECT,
    json("item", "delete", "REQ-LOGIN"),
    json("item", "delete", "REQ-CRLF"),
    json("item", "delete", "ADR-WEBAUTHN"),
    json("project", "validate"),
  ),
  test(
    "write/move",
    PROJECT,
    json("item", "move", "GOAL-FAST", "docs/sub/goals.mara.md"),
    json("item", "move", "REQ-UNICODE", "docs/crlf.mara.md", "--line", "3"),
    json("project", "validate"),
    run("item", "move", "ADR-WEBAUTHN", "docs/ignored/n.mara.md"),
  ),
  test(
    "write/rename",
    PROJECT,
    json("item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"),
    json("project", "validate"),
    json("item", "rename", "REQ-SIGN-IN", "GOAL-X"),
    json("item", "rename", "REQ-SIGN-IN", "REQ-UNICODE"),
  ),
  test(
    "write/modes",
    { ...PROJECT, "docs/crlf.mara.md": { bytes: PROJECT["docs/crlf.mara.md"], mode: 0o640 } },
    json("item", "update", "REQ-CRLF", "--title", "Keeps its mode"),
  ),
  test(
    "convert",
    {
      ".mara/project.toml":
        'format_version = 3\n\n[project]\nname = "p"\nschema = ".mara/schema.yaml"\n\n[content]\ninclude = ["docs/**/*.mara.md"]\n',
      ".mara/schema.yaml":
        "format_version: 3\nflavours:\n  requirement:\n    description: An obligation.\n    use_when: [x]\n    avoid_when: []\n    distinguish_from: {}\n    id_prefix: REQ-\n    body: required\n    fields:\n      status: {type: enum, values: [draft]}\nrelations:\n  depends_on:\n    description: Needs.\n    source: [requirement]\n    target: [requirement]\n    inverse: required_by\n",
      "docs/a.mara.md": `# A\n\n:::mara requirement REQ-A\n:mid: ${mid(1)}\n:title: A\n:status: draft\n:depends_on: REQ-B\n\nNames [[REQ-B]].\n:::\n`,
      "docs/b.mara.md": `:::mara requirement REQ-B\n:mid: ${mid(2)}\n:title: B\n:status: draft\n\nBody.\n:::\n`,
    },
    json("project", "validate"),
    json("project", "convert"),
    json("project", "validate"),
    json("project", "convert"),
  ),

  // Rules.
  ...both("rules/validate", ["project", "validate"], LEAN),
  ...both("rules/list", ["query", "list"], LEAN),
  ...both("rules/execute", ["query", "execute", "requirement-basis"], LEAN),
  ...both("rules/view", ["query", "view", "enforcement-map"], LEAN),
  ...both("rules/view/input", ["query", "view", "file-grounding", "--input", "path=src/"], LEAN),
  ...both("rules/report", ["query", "report", "tests-passed", ...GATE("REQ-UNICODE")], LEAN),
  test(
    "rules/report/failure",
    { ...LEAN, "src/login.rs": "fn login() {}\n" },
    json("query", "report", "requirement-enforced", "--id", "REQ-LOGIN"),
    run("query", "report", "requirement-enforced", "--id", "REQ-LOGIN"),
  ),
  ...[
    ["passed", "REQ-LOGIN", LEAN_RUST],
    ["failed", "REQ-UNICODE", LEAN_RUST],
    ["no-test-at-the-basic-level", "REQ-LOGIN", LEAN],
  ].map(([id, subject, files]) =>
    test(`rules/gate/${id}`, files, json("query", "gate", "tests-passed", ...GATE(subject))),
  ),
  test(
    "rules/faults",
    {
      ...LEAN,
      ".mara/rules/invariants.dl": '.include "mara.dl"\n.decl x(a: symbol)\nx(a) :- y(a).\n',
    },
    json("project", "validate"),
  ),
  test(
    "rules/refused-construct",
    {
      ...LEAN,
      ".mara/rules/invariants.dl":
        '.include "mara.dl"\n.decl x(a: symbol)\n.input x(IO=file, filename="/etc/passwd")\n',
    },
    json("project", "validate"),
  ),
  test(
    "rules/output",
    LEAN,
    json("query", "execute", "requirement-basis", "--output", "rows.json"),
  ),

  // Reports of test runners.
  // Each reads a real report beside the sources of its tests.
  ...[
    ["nextest", "nextest.xml", ["--cargo-metadata", "metadata.json"], "nextest"],
    ["pytest", "pytest.xml", [], "pytest"],
    ["vitest", "vitest.json", [], "vitest"],
    ["go-test", "go-test.json", ["--go-list", "go-list.json"], "go"],
    ["bats", "bats.xml", ["--base-path", "test"], "bats"],
    ["pg_prove", "tap", [], "pg_prove"],
    ["blood", "blood.json", ["--source", "src/store_tests.blood"], "blood"],
    ["apex", "apex.json", ["--sfdx-project", "sfdx-project.json"], "apex"],
    ["lspec", "lspec.txt", ["--source", "Notes.lean"], "lspec"],
  ].map(([reporter, report, options, sources]) =>
    test(
      `results/${reporter}`,
      { ...EMPTY, ...REPORTS, ...tree(path.join(fixtures, sources)) },
      json("results", "read", report, "--reporter", reporter, "--candidate", "now", ...options),
    ),
  ),

  // MCP.
  test("mcp/tools", PROJECT, mcp(initialize, ready, { method: "tools/list" })),
  test(
    "mcp/reads",
    LEAN,
    mcp(
      initialize,
      ready,
      call("project_validate"),
      call("item_list", { limit: 2 }),
      call("search", { query: "passkey" }),
      call("get", { node: "REQ-LOGIN" }),
      call("relation_list", { node: "REQ-LOGIN" }),
      call("query_view", { name: "file-grounding", input: { path: ["src/login.rs"] } }),
    ),
  ),
  test(
    "mcp/writes",
    PROJECT,
    mcp(
      initialize,
      ready,
      call("item_create", {
        type: "goal",
        path: LOGIN,
        title: "By MCP",
        field: ["status=draft"],
        body: "x",
      }),
      call("item_rename", { "id-or-mid": "REQ-LOGIN", "new-id": "REQ-SIGN-IN" }),
      call("project_fix"),
    ),
  ),
  test(
    "mcp/errors",
    PROJECT,
    mcp(
      initialize,
      ready,
      call("nothing"),
      call("get"),
      call("get", { node: 7 }),
      call("get", { node: "REQ-NONE" }),
      call("item_list", { colour: "red" }),
      { method: "nothing" },
    ),
  ),

  // Mara's own project at the release, with its grammars.
  ...[
    ["validate", "project", "validate"],
    ["items", "item", "list", "--limit", "100"],
    ["search", "search", "write lock", "--limit", "50"],
    ["search/requirements", "search", "stale daemon", "--type", "requirement"],
    ["get/document", "get", "docs/hosts.mara.md"],
    ["get/item", "get", "REQ-WRITERS-SERIALIZED"],
    ["relations", "relation", "list", "REQ-WRITERS-SERIALIZED"],
    ["relations/rust", "relation", "list", "crates/mara/src/write.rs"],
    ["enforcement-map", "query", "view", "enforcement-map", "--limit", "100"],
    [
      "grounding",
      "query",
      "view",
      "file-grounding",
      "--input",
      "path=crates/mara/src/",
      "--limit",
      "100",
    ],
    [
      "snapshot",
      "query",
      "execute",
      "verification-snapshot",
      "--input",
      "snapshot_revision=r",
      "--limit",
      "100",
    ],
  ].map(([id, ...args]) => test(`self/${id}`, SELF, json(...args))),
];
