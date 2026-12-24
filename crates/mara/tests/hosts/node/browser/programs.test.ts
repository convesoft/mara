// Compare browser fact rows, explanations and arithmetic with CLI direct mode. Runtime faults
// must make the outcome unavailable.

import assert from "node:assert/strict";
import type { Browser } from "playwright";
import { afterAll, beforeAll, describe, test } from "vitest";

import {
  type Arguments,
  type Json,
  type Page,
  type Server,
  cliStats,
  launchBrowser,
  openPage,
  requireSouffle,
  startServer,
} from "../support/hosts.ts";
import { PROGRAMS_LINE, admitted, bothSeverities, declare, invariant, mid } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

/** Copy each fact relation into one that starts with an item's MID. */
const FACTS = `.include "mara.dl"
.decl note(text: symbol)

.decl r_item(mid: Mid, type: Type, id: Id, status: Status, path: Path, line: number)
r_item(m, t, i, s, p, l) :- item(m, t, i, s, p, l).
.decl r_title(mid: Mid, text: symbol)
r_title(m, t) :- title(m, t).
.decl r_revision(mid: Mid, hash: symbol)
r_revision(m, h) :- revision(m, h).
.decl r_field(mid: Mid, key: symbol, value: symbol)
r_field(m, k, v) :- field(m, k, v).
.decl r_edge(src: Mid, rel: Rel, dst: Mid, path: Path, line: number)
r_edge(s, r, d, p, l) :- edge(r, s, d, p, l).
.decl r_folded(mid: Mid, text: symbol, folded: symbol)
r_folded(m, t, f) :- title(m, t), folded(t, f).
r_folded(m, v, f) :- field(m, _, v), folded(v, f).
.decl r_complete(mid: Mid, source: symbol)
r_complete(m, s) :- item(m, _, _, _, _, _), source_complete(s).
.decl r_note(mid: Mid, text: symbol)
r_note(m, t) :- item(m, _, _, _, _, _), note(t).
`;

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

/** Join `item`, `field` and `edge` and gate on a supplied input. */
const JOIN = `.include "mara.dl"
.decl joined(m: Mid, n: Mid, o: symbol)
joined(m, n, o) :- item(m, "requirement", _, "accepted", _, _), field(m, "owner", o),
    edge("satisfies", m, n, _, _).
.decl result(m: Mid, r: symbol)
.decl subject(m: Mid)
subject(m) :- item(m, "requirement", _, _, _, _).
.decl condition(m: Mid, r: symbol)
condition(m, r) :- subject(m), result(m, r), r != "pass".
`;

const JOIN_ENTRIES =
  invariant("joined", "p.dl", "joined", "error") +
  '\n[gates.release]\nprogram = ".mara/rules/p.dl"\ndescription = "d"\n' +
  'subjects = ["subject"]\nconditions = ["condition"]\ninputs = ["result"]\n';

const NEGATION = `.include "mara.dl"
.decl incoming(m: Mid)
incoming(m) :- edge(_, _, m, _, _).
.decl lonely(m: Mid)
lonely(m) :- item(m, "requirement", _, "accepted", _, _), !incoming(m).
.decl unlinked(m: Mid)
unlinked(m) :- item(m, "requirement", _, "draft", _, _), !edge(_, m, _, _, _).
.type At = [m: symbol, line: number]
.decl at(a: At)
at([m, l]) :- item(m, _, _, _, _, l).
.decl placed(m: Mid)
placed(m) :- at([m, _]), item(m, "need", _, _, _, _).
.comp Typed<T> {
    .decl of(m: T)
    of(m) :- item(m, "need", _, _, _, _).
}
.init needs = Typed<Mid>
.decl component(m: Mid)
component(m) :- needs.of(m).
.decl linked(a: Mid, b: Mid) eqrel
linked(a, b) :- edge("satisfies", a, b, _, _).
.decl connected(m: Mid)
connected(m) :- linked(m, x), x != m, item(x, "requirement", _, _, _, _).
`;

const UNWRITABLE = `.include "mara.dl"
.decl result(m: Mid, r: symbol)
.decl score(m: Mid, n: number)
.decl subject(m: Mid)
subject(m) :- item(m, "requirement", _, _, _, _).
.decl condition(m: Mid, r: symbol)
condition(m, r) :- subject(m), result(m, r).
.decl low(m: Mid, n: number)
low(m, n) :- subject(m), score(m, n).
.decl titled(m: Mid, t: symbol)
titled(m, t) :- title(m, t), item(m, "requirement", _, "draft", _, _).
`;

const AGGREGATE = `.include "mara.dl"
.decl counted(m: Mid, c: number)
counted(m, c) :- item(m, "need", _, _, _, _), c = count : item(_, _, _, _, _, _).
.decl total(c: number)
total(c) :- c = count : item(_, _, _, _, _, _).
.decl crowded(m: Mid)
crowded(m) :- item(m, "need", _, _, _, _), total(c), c > 1.
`;

/** The proof steps of `proof`, depth first. */
function nodes(proof: Json): Json[] {
  return [proof, ...(proof.children ?? []).flatMap(nodes)];
}

/**
 * `query report` with `args` in `workspace` and in CLI direct mode, between `project validate`,
 * and `query gate` with `gate` where given, before and after it, which it must leave as they were.
 * Returns the report of CLI direct mode.
 */
async function report(workspace: Compared, args: Arguments, { gate }: { gate?: Arguments } = {}) {
  const outcomes = async () => [
    await workspace.request("project_validate"),
    gate ? await workspace.request("query_gate", gate) : null,
  ];
  const before = await outcomes();
  const reported = await workspace.request("query_report", args);
  assert.deepEqual(await outcomes(), before, `the report of ${JSON.stringify(args)} changed them`);
  return reported;
}

/** Every row of a report has a proof. */
function explained(report: Json) {
  assert.ok(report.rows.length > 0, JSON.stringify(report));
  for (const row of report.rows) {
    assert.ok(row.proof, JSON.stringify(row));
  }
}

describe("programs in a browser workspace give the rows and proofs of CLI direct mode", { timeout: 600_000 }, () => {
  let server: Server;
  let browser: Browser;
  let page: Page;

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

  test("each fact relation and a supplied input read back through a query", async () => {
    const workspace = await Compared.create(page, "facts");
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
    const workspace = await Compared.create(page, "programs");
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

  test("rows of invariants and gates are explained with the proofs of CLI direct mode", async () => {
    const workspace = await Compared.create(page, "programs");
    await declare(workspace, JOIN, JOIN_ENTRIES);
    const failing = { name: "release", id: "REQ-A", input: { result: [[mid(1), "fail"]] } };
    const gate = { ...failing, id: ["REQ-A"] };
    explained(await report(workspace, { name: "joined", id: "REQ-A" }, { gate }));
    explained(await report(workspace, failing, { gate }));

    const entries = ["lonely", "unlinked", "placed", "component", "connected"];
    await declare(workspace, NEGATION, entries.map((name) => invariant(name, "p.dl", name, "warning")).join(""));
    for (const [name, id] of [
      ["lonely", "REQ-A"],
      ["unlinked", "REQ-B"],
      ["component", "NEED-ONE"],
      ["connected", "NEED-ONE"],
    ]) {
      explained(await report(workspace, { name, id }));
    }
    const placed = await report(workspace, { name: "placed", id: "NEED-ONE" });
    explained(placed);
    assert.equal(placed.rows[0].proof.children[0].atom, "at(record #1)");

    await declare(workspace, `.include "mara.dl"\n.decl early(m: Mid)\nearly(m) :- item(m, _, i, _, _, _), i < "Z".\n`, invariant("early", "p.dl", "early", "warning"));
    const early = await report(workspace, { name: "early", id: "REQ-A" });
    explained(early);
    // No constraint leaf: the proof's step has the one `item` atom of its rule.
    const children = early.rows[0].proof.children;
    assert.deepEqual(children.map((child: Json) => child.relation), ["item"], JSON.stringify(early));

    const release =
      '\n[gates.release]\nprogram = ".mara/rules/p.dl"\ndescription = "d"\n' +
      'subjects = ["subject"]\nconditions = ["condition", "low"]\ninputs = ["result", "score"]\n';
    await declare(workspace, UNWRITABLE, release + invariant("titled", "p.dl", "titled", "warning"));
    const results = [
      [mid(1), "a\nb"],
      [mid(1), "a\\nb"],
      [mid(1), 'q"x'],
      [mid(1), "plain"],
    ];
    const input = { result: results, score: [[mid(1), -1]] };
    const scored = { name: "release", id: ["REQ-A"], input };
    const unwritable = await report(workspace, { name: "release", id: "REQ-A", input }, { gate: scored });
    assert.equal(unwritable.rows.filter((row: Json) => row.proof).length, 1, JSON.stringify(unwritable));
    const document = workspace.supplied.files.get("docs/a.mara.md")!.toString("utf8");
    await workspace.write("docs/a.mara.md", document.replace("### Héllo", '### Say "hi"'));
    const quoted = await report(workspace, { name: "titled", id: "REQ-B" }, { gate: scored });
    assert.match(quoted.rows[0].unexplained, /quote/);
    await workspace.write("docs/a.mara.md", document);

    const aggregates = invariant("counted", "p.dl", "counted", "warning") + invariant("crowded", "p.dl", "crowded", "warning");
    await declare(workspace, AGGREGATE, aggregates);
    for (const name of ["counted", "crowded"]) {
      const counted = await report(workspace, { name, id: "NEED-ONE" });
      assert.equal(counted.report.outcome, "failed");
      assert.ok(counted.rows.length > 0 && counted.rows.every((row: Json) => row.unexplained), JSON.stringify(counted));
    }
  });

  test("record identity follows types and visible encounters within each root proof", async () => {
    const workspace = await Compared.create(page, "programs");
    const text = 'quoted ", record #99, " here, record #1 (é)';
    const document = workspace.supplied.files.get("docs/a.mara.md")!.toString("utf8");
    await workspace.write("docs/a.mara.md", document.replace("### Héllo", `### ${text}`));
    const program = `.include "mara.dl"
.type A = [x: number]
.type Alias = A
.type B = [x: number]
.type C = [x: number, y: number]
.decl choice(n: number)
choice(1).
choice(2).
.decl mixed(m: Mid, n: number, empty: A, a: A, b: B, t: symbol, c: C, again: A, alias: Alias)
mixed(m,n,nil,[n],[n],t,[n,n],[n],[n]) :- title(m,t), choice(n).
.decl records(m: Mid, n: number)
records(m,n) :- mixed(m,n,_,_,_,_,_,_,_).
`;
    await declare(workspace, program, invariant("records", "p.dl", "records", "warning"));
    const args = { name: "records", id: "REQ-B" };
    const browser = await workspace.browser("query_report", args, { debugStats: true });
    // One readiness round, then one per selected row.
    assert.deepEqual([browser.stats.program_runs, browser.stats.subprocess_spawns], [3, 0]);
    const result = await report(workspace, args);
    explained(result);
    assert.deepEqual(result.rows.map((row: Json) => row.values), [[mid(2), 1], [mid(2), 2]]);
    for (const { values: [m, n], proof } of result.rows) {
      assert.equal(
        proof.children[0].atom,
        `mixed("${m}", ${n}, record #0, record #1, record #2, "${text}", record #3, record #1, record #1)`,
      );
    }
    const stats = cliStats(workspace.root, "query_report", args);
    assert.deepEqual([stats.program_runs, stats.subprocess_spawns], [1, 1]);
  });

  test("hidden negation tuples and subproof references consume no record labels", async () => {
    const workspace = await Compared.create(page, "programs");
    const program = `.include "mara.dl"
.type R = [x: number]
.decl seen(r: R, m: Mid)
seen([l],m) :- item(m,_,_,_,_,l).
.decl deep(m: Mid, a: R, b: R)
deep(m,[101],[102]) :- title(m,_).
.decl bridge(m: Mid)
bridge(m) :- deep(m,_,_).
.decl branch(m: Mid)
branch(m) :- bridge(m), title(m,_).
.decl visible(m: Mid, r: R)
visible(m,[102]) :- title(m,_).
.decl result(m: Mid)
result(m) :- !seen([99],_), branch(m), !seen([100],m), visible(m,_), !seen([102],m).
`;
    await declare(workspace, program, invariant("result", "p.dl", "result", "warning"));
    const result = await report(workspace, { name: "result", id: "REQ-A" });
    explained(result);
    // Soufflé sends the depth-four step in a later reply, after the root's other children.
    const [wildcard, branch, first, visible, repeated] = result.rows[0].proof.children;
    assert.equal(wildcard.absent, "seen([99],_)");
    assert.equal(first.absent, `seen(record #1, "${mid(1)}")`);
    assert.equal(visible.atom, `visible("${mid(1)}", record #2)`);
    assert.equal(repeated.absent, `seen(record #2, "${mid(1)}")`);
    assert.equal(branch.children[0].children[0].atom, `deep("${mid(1)}", record #3, record #2)`);
  });

  test("a subproof reference to a relation that Soufflé makes is expanded", async () => {
    const workspace = await Compared.create(page, "programs");
    // As in lean's rule for `not_run`, `candidate(_)` shares no variable with the other atoms, so
    // Soufflé moves it to the relation `+disconnected<n>()`, here past its depth limit.
    const program = `.include "mara.dl"
.decl result(m: Mid, r: symbol)
.decl candidate(r: symbol)
candidate(r) :- result(_,r), !item(r,_,_,_,_,_).
.decl state(m: Mid, s: symbol)
state(m,"not_run") :- item(m,"requirement",_,_,_,_), candidate(_), !result(m,_).
.decl linked(m: Mid, s: symbol)
linked(m,s) :- title(m,_), state(m,s).
.decl condition(m: Mid, s: symbol)
condition(m,s) :- linked(m,s), s != "pass".
.decl subject(m: Mid)
subject(m) :- item(m,"requirement",_,_,_,_).
`;
    const entry =
      '\n[gates.release]\nprogram = ".mara/rules/p.dl"\ndescription = "d"\n' +
      'subjects = ["subject"]\nconditions = ["condition"]\ninputs = ["result"]\n';
    await declare(workspace, program, entry);
    const args = { name: "release", id: "REQ-A", input: { result: [["other", "now"]] } };
    const result = await report(workspace, args, { gate: { ...args, id: ["REQ-A"] } });
    explained(result);
    assert.equal(result.report.outcome, "failed");
    const steps = nodes(result.rows[0].proof);
    assert.ok(steps.some((step) => step.atom?.startsWith("+disconnected")), JSON.stringify(result));
    const supplied = steps.filter((step) => step.input);
    assert.deepEqual(supplied, [{ input: "result", values: ["other", "now"] }]);
  });

  test("the escaped proof includes its final record labels at the 32 KiB boundary", async () => {
    const workspace = await Compared.create(page, "programs");
    // Pack twenty records before the first visible one so the raw handle takes more digits.
    await declare(workspace, `.include "mara.dl"
.type R = [x: number]
.decl seen(r: R)
seen([n]) :- n = range(0,20).
.decl result(m: Mid)
result(m) :- item(m,_, "REQ-A",_,_,_), item(b,_, "REQ-B",_,_,_), title(b,_), !seen([101]).
`, invariant("result", "p.dl", "result", "warning"));
    const document = workspace.supplied.files.get("docs/a.mara.md")!.toString("utf8");
    const row = async (padding: number) => {
      const title = 'é "record #99"' + "x".repeat(padding);
      await workspace.write("docs/a.mara.md", document.replace("### Héllo", `### ${title}`));
      const result = await workspace.request("query_report", { name: "result", id: "REQ-A" });
      assert.equal(result.error, undefined, JSON.stringify(result.error));
      return result.rows[0];
    };
    const size = (proof: Json) => Buffer.byteLength(JSON.stringify(proof));
    const sample = await row(0);
    assert.deepEqual(nodes(sample.proof).flatMap((node) => node.absent ?? []), ["seen(record #1)"]);
    const padding = 32768 - size(sample.proof);
    assert.equal(size((await row(padding)).proof), 32768);
    assert.match((await row(padding + 1)).unexplained, /32769 bytes, more than the 32768/);
  });

  test("record proofs stop above 1,000 steps before checking byte size", async () => {
    const workspace = await Compared.create(page, "programs");
    // 1 root + 9 groups of (1 + 10 branches of (1 + 10 leaves)) = 1,000.
    const ten = Array.from({ length: 10 }, (_, n) => n);
    const nine = ten.slice(1);
    const facts = nine.map((i) => `d${i}(${i})`).join(", ");
    const branches = ten.map((i) => `b${i}(m,_)`).join(", ");
    const program = `.include "mara.dl"
.type R = [x: number]
${nine.map((i) => `.decl d${i}(n: number)
d${i}(${i}).`).join("\n")}
${ten.map((i) => `.decl b${i}(m: Mid, r: R)
b${i}(m,[${i}]) :- title(m,_), ${facts}.`).join("\n")}
${nine.map((i) => `.decl g${i}(m: Mid, r: R)
g${i}(m,[${i}]) :- ${branches}.`).join("\n")}
.decl result(m: Mid)
result(m) :- ${nine.map((i) => `g${i}(m,_)`).join(", ")}`;
    for (const extra of ["", ", title(m,_)"]) {
      await declare(workspace, `${program}${extra}.\n`, invariant("result", "p.dl", "result", "warning"));
      const result = await workspace.request("query_report", { name: "result", id: "REQ-A" });
      assert.match(result.rows[0].unexplained, extra ? /more than 1000 steps/ : /more than the 32768/);
    }
  });

  test("a gate supports 22 columns and its provenance supports 20", async () => {
    const workspace = await Compared.create(page, "programs");
    const entries = `
[gates.width]
program = ".mara/rules/p.dl"
description = "Check a wide condition."
subjects = ["subject"]
conditions = ["wide"]
`;
    const gate = { name: "width", id: ["REQ-A"] };
    const reportArgs = { name: "width", id: "REQ-A" };
    const program = (numbers: number[]) => `.include "mara.dl"
.decl subject(m: Mid)
subject(m) :- item(m, _, _, _, _, _).
.decl wide(m: Mid, ${numbers.map((n) => `c${n}: number`).join(", ")})
wide(m, ${numbers.join(", ")}) :- subject(m).
`;
    const numbers = Array.from({ length: 22 }, (_, n) => n);
    await declare(workspace, program(numbers.slice(0, 19)), entries);
    const result = await workspace.request("query_report", reportArgs);
    assert.equal(result.report.outcome, "failed");
    explained(result);

    await declare(workspace, program(numbers.slice(0, 20)), entries);
    const aborted = await workspace.request("query_report", reportArgs);
    assert.equal(aborted.report.outcome, "unavailable");
    assert.deepEqual(aborted.rows, []);
    assert.equal(aborted.diagnostics[0].code, "program-fault");
    assert.match(aborted.diagnostics[0].message, /provenance.*19 literals.*20 columns/);

    await declare(workspace, program(numbers.slice(0, 21)), entries);
    const evaluated = await workspace.request("query_gate", gate);
    assert.equal(evaluated.gate.outcome, "failed");
    assert.deepEqual(evaluated.items[0].rows[0].values, [mid(1), ...numbers.slice(0, 21)]);

    await declare(workspace, program(numbers), entries);
    const failed = await workspace.request("query_gate", gate);
    assert.equal(failed.gate.outcome, "unavailable");
    assert.equal(failed.items[0].outcome, "unavailable");
    assert.deepEqual(failed.items[0].rows, []);
    assert.equal(failed.diagnostics[0].code, "program-fault");
    assert.match(failed.diagnostics[0].message, /22 columns per relation.*Split.*shared key\.$/);
    const stats = cliStats(workspace.root, "query_gate", gate);
    assert.deepEqual([stats.program_runs, stats.subprocess_spawns], [1, 1]);
    const browser = await workspace.browser("query_gate", gate, { debugStats: true });
    assert.equal(browser.stats.program_runs, 1);

    const unused = program(numbers).replaceAll("wide(", "unused(");
    await declare(workspace, `${unused}.decl wide(m: Mid)\nwide(m) :- subject(m).\n`, entries);
    assert.equal((await workspace.request("query_gate", gate)).gate.outcome, "failed");

    await declare(workspace, program(numbers).replace("21) :-", '"bad") :-'), entries);
    const invalid = await workspace.request("query_gate", gate);
    assert.equal(invalid.diagnostics[0].code, "program-error");
    assert.match(invalid.diagnostics[0].message, /type mismatch/);
  });

  test("provenance explains 19 body literals and faults before producing rows at 20", async () => {
    const workspace = await Compared.create(page, "programs");
    const schema = workspace.supplied.files.get(".mara/schema.toml")!.toString("utf8");
    await workspace.write(".mara/schema.toml", `${schema}\n[types.need.fields.tags]\nkind = "text"\nrepeatable = true\n`);
    const tags = Array.from({ length: 64 }, (_, n) => `tag-${n}`);
    const document = workspace.supplied.files.get("docs/a.mara.md")!.toString("utf8");
    const fields = tags.map((tag) => `| Tags | ${tag} |`).join("\n");
    await workspace.write("docs/a.mara.md", document.replace("| ID | NEED-ONE |", `| ID | NEED-ONE |\n${fields}`));
    const entries = `
[gates.links]
program = ".mara/rules/p.dl"
description = "Items with incoming links fail."
subjects = ["subject"]
conditions = ["incoming"]
`;
    const args = { name: "links", id: "NEED-ONE" };
    for (const count of [15, 16, 64]) {
      const atoms = tags.slice(0, count).map((tag) => `folded("${tag}", _)`);
      await declare(workspace, `.include "mara.dl"
.decl subject(m: Mid)
subject(m) :- item(m, _, _, _, _, _).
.decl incoming(m: Mid, s: Mid)
incoming(m, s) :- edge(_, s, m, _, _), item(s, _, _, _, _, 5), title(s, t), folded(t, _), ${atoms.join(", ")}.
`, entries);
      const gate = await workspace.request("query_gate", { name: "links", id: ["NEED-ONE", "REQ-A"] });
      assert.deepEqual(gate.items.map((item: Json) => item.outcome), ["failed", "passed"]);
      const result = await workspace.request("query_report", args);
      if (count === 15) {
        assert.equal(result.report.outcome, "failed");
        assert.equal(result.rows[0].proof.children.length, 19);
        continue;
      }
      assert.equal(result.report.outcome, "unavailable");
      assert.deepEqual(result.rows, []);
      assert.equal(result.diagnostics[0].code, "program-fault");
      assert.match(result.diagnostics[0].message, /provenance.*helper relations.*19 literals.*20 columns/);
      const stats = cliStats(workspace.root, "query_report", args);
      assert.deepEqual([stats.program_runs, stats.subprocess_spawns], [1, 1]);
      const browser = await workspace.browser("query_report", args, { debugStats: true });
      assert.equal(browser.stats.program_runs, 1);
    }
  });

  test("an ancestry closure over a chain of 8 links is expanded", async () => {
    const workspace = await Compared.create(page, "programs");
    const schema = workspace.supplied.files.get(".mara/schema.toml")!.toString("utf8");
    await workspace.write(
      ".mara/schema.toml",
      `${schema}\n[relations.decomposes]\ninverse = "decomposed_by"\n` +
        'description = "The source refines the target."\ntargets = { requirement = ["requirement"] }\n',
    );
    const step = (n: number) => {
      const row = n === 8 ? "" : `| Decomposes | [C${n + 1}](#${mid(20 + n + 1)}) |\n`;
      return (
        `<a id="${mid(20 + n)}"></a>\n\n### Step ${n}\n\n| Type | Requirement |\n| --- | --- |\n` +
        `| ID | C${n} |\n| Status | Draft |\n${row}\nThe body.\n`
      );
    };
    const chain = Array.from({ length: 9 }, (_, n) => step(n));
    await workspace.write("docs/chain.mara.md", `# Chain\n\n---\n\n${chain.join("\n---\n\n")}`);
    const program = `.include "mara.dl"
.decl above(a: Mid, b: Mid)
above(a, b) :- edge("decomposes", a, b, _, _).
above(a, c) :- above(a, b), edge("decomposes", b, c, _, _).
.decl deep(a: Mid, b: Mid)
deep(a, b) :- above(a, b), item(a, _, "C0", _, _, _), item(b, _, "C8", _, _, _).
`;
    await declare(workspace, program, invariant("deep", "p.dl", "deep", "warning"));
    const reported = await report(workspace, { name: "deep", id: "C0" });
    explained(reported);
    const leaves = nodes(reported.rows[0].proof).filter((node) => node.relation === "edge");
    assert.equal(leaves.length, 8, JSON.stringify(reported));
  });

  test("a failed conversion reports the executing rule and makes every outcome unavailable", async () => {
    const workspace = await Compared.create(page, "programs");
    const program = `.include "mara.dl"
.decl bad(m: Mid)
bad(m) :- item(m, _, _, "draft", _, _), to_number("7") > 0.
bad(m) :- field(m, "owner", v), to_number(v) > 0.
`;
    await declare(workspace, program, bothSeverities("p.dl", "bad"));
    const validated = await workspace.request("project_validate");
    assert.equal(validated.valid, false);
    const [fault] = validated.diagnostics;
    assert.equal(validated.diagnostics.length, 1);
    assert.deepEqual([fault.code, fault.path, fault.line], ["program-fault", ".mara/rules/p.dl", 4]);
    assert.match(fault.message, /to_number\("abc"\)/);
    for (const [operation, name] of [["query_execute", "as-query"], ["query_view", "as-view"]]) {
      const { error } = await workspace.request(operation, { name });
      assert.equal(error.code, "program-failed");
      assert.deepEqual(error.diagnostics, [fault]);
    }
    const gate = await workspace.request("query_gate", { name: "as-gate", id: ["REQ-A", "NEED-ONE"] });
    assert.equal(gate.gate.outcome, "unavailable");
    assert.deepEqual(gate.items.map((item: Json) => item.outcome), ["unavailable", "unavailable"]);
    assert.deepEqual(gate.diagnostics, [fault]);
    const result = await workspace.request("query_report", { name: "as-error", id: "REQ-A" });
    assert.equal(result.report.outcome, "unavailable");
    assert.deepEqual(result.rows, []);
    assert.deepEqual(result.diagnostics, [fault]);
  });

  test("each runtime fault without a rule location makes the outcome unavailable", async () => {
    const workspace = await Compared.create(page, "programs");
    const copies = Array(128).fill("t").join(", ");
    for (const [what, program, reason] of [
      ["substr past the end", '.include "mara.dl"\n.decl bad(m: Mid)\nbad(m) :- title(m, t), substr(t, 100, 1) = "x".\n', /substr/],
      ["substr splitting a character", '.include "mara.dl"\n.decl bad(m: Mid, s: symbol)\nbad(m, substr(t, 0, 2)) :- title(m, t).\n', /UTF-8/],
      [
        "an output past the size limit",
        `.include "mara.dl"\n.decl n(x: number)\nn(x) :- x = range(0, 140000).\n.decl bad(m: Mid, x: number, s: symbol)\nbad(m, x, "${"x".repeat(1000)}") :- item(m, _, _, "accepted", _, _), n(x).\n`,
        /output-size limit of 64 MiB/,
      ],
      [
        "a symbol past the memory limit",
        `.include "mara.dl"\n.decl s(i: number, t: symbol)\ns(0, "x").\ns(i + 1, cat(t, t)) :- s(i, t), i < 24.\n.decl big(t: symbol)\nbig(cat(${copies})) :- s(24, t).\n.decl bad(m: Mid, c: number)\nbad(m, c) :- item(m, _, _, _, _, _), c = count : big(_).\n`,
        /memory limit of 1024 MiB/,
      ],
    ] as const) {
      await declare(workspace, program, bothSeverities("p.dl", "bad"));
      const validated = await workspace.browser("project_validate");
      const result = validated.result;
      assert.equal(result?.valid, false, `${what}: ${JSON.stringify(validated)}`);
      const faults = result.diagnostics.filter((d: Json) => d.code === "program-fault");
      assert.equal(faults.length, 1, `${what}: ${JSON.stringify(result)}`);
      const [fault] = faults;
      assert.deepEqual([fault.path, fault.line], [".mara/config.toml", PROGRAMS_LINE], `${what}: ${JSON.stringify(fault)}`);
      assert.match(fault.message, reason, what);
      assert.equal(result.diagnostics.filter((d: Json) => d.code.startsWith("as-")).length, 0, what);
      for (const name of ["query_execute", "query_view"]) {
        const failed = await workspace.browser(name, { name: name === "query_view" ? "as-view" : "as-query" });
        assert.equal(failed.error?.code, "program-failed", `${what}: ${JSON.stringify(failed)}`);
        assert.deepEqual(failed.error.reply.error.diagnostics, [fault], what);
      }
      const gate = (await workspace.browser("query_gate", { name: "as-gate", id: ["REQ-A", "NEED-ONE"] })).result;
      assert.equal(gate?.gate.outcome, "unavailable", `${what}: ${JSON.stringify(gate)}`);
      assert.deepEqual(gate.items.map((item: Json) => item.outcome), ["unavailable", "unavailable"], what);
    }
    // Lenient text functions are no fault: the rows of CLI direct mode.
    await declare(
      workspace,
      admitted(', to_number("7junk") = 7, substr("abcdef", 2, -1) = "cdef"'),
      bothSeverities("p.dl", "bad"),
    );
    const lenient = await workspace.request("project_validate");
    assert.equal(lenient.diagnostics.length, 4, JSON.stringify(lenient));
    await workspace.request("query_execute", { name: "as-query" });
    await workspace.request("query_gate", { name: "as-gate", id: ["REQ-A", "NEED-ONE"] });
  });

  test("two declared programs with the same text are two runs, as in CLI direct mode", async () => {
    const workspace = await Compared.create(page, "programs");
    for (const name of ["a.dl", "b.dl"]) {
      await workspace.write(`.mara/rules/${name}`, ".decl ready(n: number)\nready(1).\n");
    }
    await workspace.request("project_validate");
    const ours = await workspace.browser("project_validate", {}, { debugStats: true });
    assert.equal(ours.stats.program_runs, 0, "the second validation reads the kept outcomes");
    const fresh = await Compared.create(page, "programs");
    for (const name of ["a.dl", "b.dl"]) {
      await fresh.write(`.mara/rules/${name}`, ".decl ready(n: number)\nready(1).\n");
    }
    const first = await fresh.browser("project_validate", {}, { debugStats: true });
    assert.equal(first.stats.program_runs, 2, JSON.stringify(first));
    assert.equal(cliStats(fresh.root, "project_validate").program_runs, 2);
  });

  test("integer arithmetic at the limits of 32 bits gives the rows of CLI direct mode", async () => {
    const workspace = await Compared.create(page, "programs");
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
