// Runtime faults and programs past the limit of columns must make the outcome of a browser
// workspace unavailable, as in CLI direct mode.

import assert from "node:assert/strict";
import { describe, test } from "vitest";

import { type Json, browserSuite, cliStats } from "../support/hosts.ts";
import { PROGRAMS_LINE, admitted, bothSeverities, declare, entriesFail, explained, mid, onlyFault } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

describe("programs in a browser workspace give the rows and proofs of CLI direct mode", { timeout: 600_000 }, () => {
  const suite = browserSuite({ souffle: true });

  test("a gate supports 22 columns and its provenance supports 20", async () => {
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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

  test("a failed conversion reports the executing rule and makes every outcome unavailable", async () => {
    const workspace = await Compared.create(suite.page, "programs");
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
    const workspace = await Compared.create(suite.page, "programs");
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
      const fault = onlyFault(validated, what);
      assert.deepEqual([fault.path, fault.line], [".mara/config.toml", PROGRAMS_LINE], `${what}: ${JSON.stringify(fault)}`);
      assert.match(fault.message, reason, what);
      assert.equal(validated.result.diagnostics.filter((d: Json) => d.code.startsWith("as-")).length, 0, what);
      await entriesFail(workspace, fault, what);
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
});
