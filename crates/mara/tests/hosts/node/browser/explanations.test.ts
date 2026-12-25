// Compare the explanations of a browser workspace, their proofs and record labels, with CLI direct
// mode.

import assert from "node:assert/strict";
import { describe, test } from "vitest";

import { type Arguments, type Json, browserSuite, cliStats } from "../support/hosts.ts";
import { declare, explained, invariant, mid } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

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

describe("programs in a browser workspace give the rows and proofs of CLI direct mode", { timeout: 600_000 }, () => {
  const suite = browserSuite({ souffle: true });

  test("rows of invariants and gates are explained with the proofs of CLI direct mode", async () => {
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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

  test("an ancestry closure over a chain of 8 links is expanded", async () => {
    const workspace = await Compared.create(suite.page, "programs");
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
});
