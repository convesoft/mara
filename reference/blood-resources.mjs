// The checks of `dev verify blood` on the texts that the port embeds: they are those of the Rust
// program, and a changed, missing or unreadable source never leaves an older text behind. blood.mjs
// runs them and holds their markers.

import fs from "node:fs";
import path from "node:path";
import { Copy, REFUSED, refusal, RESOURCES, run } from "./blood-copy.mjs";
import { checkout } from "./support.mjs";

/** The pairs of path and text that the Rust `mara project init` writes, in its order. */
async function initialized(rust, directory, template) {
  fs.mkdirSync(directory);
  const args = ["--format", "json", "project", "init", "--template", template];
  const { status, stdout, stderr } = await rust(args, directory);
  if (status !== 0) throw new Error(`mara project init --template ${template}: ${stderr}`);
  const { created } = JSON.parse(stdout);
  return created.map((name) => [name, fs.readFileSync(path.join(directory, name), "utf8")]);
}

/** The instructions of the Rust MCP server started in `cwd` with `args`. */
async function instructions(rust, args, cwd) {
  const params = {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "verify", version: "1" },
  };
  const request = JSON.stringify({ jsonrpc: "2.0", id: 1, method: "initialize", params });
  const { stdout } = await rust([...args, "mcp"], cwd, `${request}\n`);
  return JSON.parse(stdout.split("\n")[0]).result.instructions;
}

/** The texts that the port embeds, printed by a program of the workspace, against the Rust ones. */
export async function checkResources(copy) {
  const surfaces = ["Cli", "McpBound", "McpUnbound"];
  const guides = ["Project", "Nothing"].flatMap((found) =>
    surfaces.map((surface) => ({ key: `${found} ${surface}`, args: `.${found}, .${surface}` })),
  );
  const probe = copy.fresh();
  // The guide is private to its namespace, and a second `main` needs one of its own.
  copy.add(
    `blood/mara/${probe}.blood`,
    `namespace mara

@derive(std.Json)
pub struct ProbeText { pub group: str, pub key: str, pub text: str }

pub fn ${probe}() -> Vec<ProbeText> {
    let all = [
        ProbeText { group: "shared", key: "catalog", text: mara.resources.CATALOG.clone() },
        ProbeText { group: "shared", key: "reporters", text: mara.resources.REPORTERS.clone() },
${guides.map(({ key, args }) => `        ProbeText { group: "guide", key: "${key}", text: render_guide(${args}) },`).join("\n")}
    ]
    for file in mara.resources.TEMPLATES {
        all.push(ProbeText { group: file.template.clone(), key: file.path.clone(), text: file.text.clone() })
    }
    for file in mara.resources.QUERIES {
        all.push(ProbeText { group: "queries", key: file.path.clone(), text: file.text.clone() })
    }
    all
}
`,
  );
  copy.add(
    `blood/mara/${probe}_main.blood`,
    `namespace mara.${probe}_main

pub fn main() -> u8 needs { std.sys.Stdio } {
    let written = try std.sys.Stdio.write_out(std.json.encode(mara.${probe}()))
    if written.is_ok() { 0 } else { 1 }
}
`,
  );
  const build = ["build", `mara.${probe}_main.main`, "--dev", "-o", "../resources-mara"];
  /** The pairs of key and text of each group, in the order of the program. */
  const embedded = async () => {
    const { status, stdout } = await run(await copy.build(build), [], { cwd: copy.scratch });
    if (status !== 0) throw new Error("the program that prints the resources failed");
    const groups = {};
    for (const { group, key, text } of JSON.parse(stdout)) (groups[group] ??= []).push([key, text]);
    return groups;
  };
  const textOf = (groups, group, key) => Object.fromEntries(groups[group])[key];
  const source = (file) => fs.readFileSync(copy.file(file), "utf8");
  /** Whether both are the same bytes; two long texts would hide the difference in the report. */
  const same = (id, expected, actual) =>
    copy.row(
      id,
      true,
      expected !== undefined && JSON.stringify(expected) === JSON.stringify(actual),
    );

  const cold = await embedded();
  const generated = source(RESOURCES);
  const catalog = "crates/mara/src/cli/code/catalog.toml";
  same("resources/catalog", source(catalog), textOf(cold, "shared", "catalog"));
  same(
    "resources/reporters",
    source("crates/mara/src/cli/results/reporters.toml"),
    textOf(cold, "shared", "reporters"),
  );
  // Read from the catalog in another way than the generator does, and never from the files there are.
  const tables = source(catalog)
    .split(/^\s*\[languages\./m)
    .slice(1);
  const tests = tables
    .filter((table) => /^\s*tests = |^[\w-]+\.tests\]/m.test(table))
    .map((table) => `queries/${table.match(/^[\w-]+/)[0]}/tests.scm`);
  const tags = source(catalog).matchAll(/\/convesoft\/mara\/\w+\/(queries\/[\w-]+\/tags\.scm)"/g);
  const queries = [...new Set([...tests, ...[...tags].map(([, file]) => file)])].sort();
  const kinds = (files) => [...new Set(files.map((file) => path.basename(file)))].sort();
  copy.row(
    "resources/query-inventory",
    { queries, kinds: ["tags.scm", "tests.scm"] },
    { queries: cold.queries.map(([file]) => file), kinds: kinds(queries) },
  );
  same(
    "resources/queries",
    queries.map((file) => [file, source(file)]),
    cold.queries,
  );

  // The Rust program of this checkout, in projects of its own.
  const home = path.join(copy.scratch, "projects");
  fs.mkdirSync(home);
  const env = { HOME: home, TMPDIR: home, MARA_NO_DAEMON: "1" };
  const rust = (args, cwd, input) =>
    run(path.join(checkout, "target/debug/mara"), args, { cwd, env }, input);
  for (const name of ["lean", "engineering", "empty"])
    same(
      `resources/template-${name}`,
      await initialized(rust, path.join(home, name), name),
      cold[name],
    );
  const [project, nothing] = [path.join(home, "lean"), path.join(home, "none")];
  fs.mkdirSync(nothing);
  for (const [found, cwd] of Object.entries({ Project: project, Nothing: nothing })) {
    const shown = {
      Cli: (await rust(["prime"], cwd)).stdout,
      McpBound: await instructions(rust, ["--project", cwd], home),
      McpUnbound: await instructions(rust, [], cwd),
    };
    for (const [surface, text] of Object.entries(shown))
      same(
        `resources/guide-${found}-${surface}`,
        text,
        textOf(cold, "guide", `${found} ${surface}`),
      );
  }

  // The same sources give the same file, whatever was there: nothing, or a damaged one.
  const states = [];
  for (const damage of [
    () => fs.rmSync(copy.file(RESOURCES)),
    () => fs.writeFileSync(copy.file(RESOURCES), generated.replace("# Mara workflow", "# Stale")),
  ]) {
    damage();
    const { status } = await copy.blood(["check"]);
    states.push({ status, same: source(RESOURCES) === generated });
  }
  copy.row("resources/regenerated", Array(2).fill({ status: 0, same: true }), states);
  // An unchanged file keeps its time, so that Blood keeps its verdicts.
  const time = () => fs.statSync(copy.file(RESOURCES)).mtimeMs;
  const before = time();
  await copy.blood(["check"]);
  copy.row("resources/unchanged-file", before, time());

  // One changed source, with every kind of character that a literal must escape, reaches the program.
  const odd = '\n# \\ \\n "$x" ${y} $$ \t \r\n# \u0001 \u007f \u00e9 \ufeff \u2028 \u{1f600}';
  const template = "crates/mara/templates/lean/rules/results.dl";
  for (const [id, file, at] of [
    ["catalog", catalog, ["shared", "catalog"]],
    ["template", template, ["lean", ".mara/rules/results.dl"]],
    ["query", "queries/go/tests.scm", ["queries", "queries/go/tests.scm"]],
  ]) {
    const kept = source(file);
    fs.writeFileSync(copy.file(file), kept + odd);
    const text = textOf(await embedded(), ...at);
    // The control: the text before the change is another one.
    copy.row(
      `resources/changed-${id}`,
      { same: true, stale: false },
      { same: text === kept + odd, stale: text === kept },
    );
    fs.writeFileSync(copy.file(file), kept);
  }

  // A source that the generator cannot read in full stops Blood, and the last file stays.
  const refuses = async (id, damage, message) => {
    const restore = damage();
    const answer = refusal(await copy.blood(["check"]), message);
    copy.row(
      `resources/${id}`,
      { ...REFUSED, kept: true },
      { ...answer, kept: source(RESOURCES) === generated },
    );
    restore();
  };
  await copy.blood(["check"]);
  await refuses(
    "missing-source",
    () => {
      const [file, aside] = [copy.file(catalog), copy.file("aside")];
      fs.renameSync(file, aside);
      return () => fs.renameSync(aside, file);
    },
    `cannot read ${catalog}`,
  );
  await refuses(
    "not-utf8",
    () => {
      const kept = source(catalog);
      fs.writeFileSync(copy.file(catalog), Buffer.concat([Buffer.from(kept), Buffer.of(255)]));
      return () => fs.writeFileSync(copy.file(catalog), kept);
    },
    `cannot read ${catalog}`,
  );
  await refuses(
    "template-not-embedded",
    () => {
      const extra = "crates/mara/templates/lean/rules/extra.dl";
      copy.add(extra, "");
      return () => fs.rmSync(copy.file(extra));
    },
    "does not embed each file",
  );
  await refuses(
    "unknown-rust-form",
    () =>
      copy.edit(
        "crates/mara/src/cli/init.rs",
        '"empty" => Some(EMPTY),',
        '"empty" => EMPTY_FILES,',
      ),
    "cannot read",
  );
  // A valid form of TOML that the generator does not know could hide a query.
  await refuses(
    "unknown-catalog-form",
    () => copy.edit(catalog, "[languages.rust]\n", '[languages.rust]\ntests.note = ""\n'),
    "cannot read `tests.note",
  );
  await refuses(
    "foreign-query",
    () => copy.edit(catalog, "/queries/yaml/tags.scm", "/queries/css/tags.scm"),
    "is no tags query of `yaml`",
  );

  // The workspace and a copy of it embed the same files. scripts/blood generates before it answers.
  const outcome = async (at) => {
    const { status } = await at.blood(["--version"]);
    if (!fs.existsSync(at.file(RESOURCES))) return status ? "refused" : "nothing";
    const same = fs.readFileSync(at.file(RESOURCES), "utf8") === generated;
    if (status) return same ? "refused" : "refused after a change";
    return same ? "left out" : "embedded";
  };
  const note = "; a note that Mara does not ship\n";
  const write = (file) => {
    const kept = fs.existsSync(copy.file(file)) ? source(file) : undefined;
    fs.writeFileSync(copy.file(file), note);
    return () =>
      kept === undefined ? fs.rmSync(copy.file(file)) : fs.writeFileSync(copy.file(file), kept);
  };
  const remove = (file) => {
    const kept = source(file);
    fs.rmSync(copy.file(file));
    return () => fs.writeFileSync(copy.file(file), kept);
  };
  for (const [id, change, file, expected] of [
    ["hidden-template", write, "crates/mara/templates/lean/.note", "left out"],
    ["hidden-note", write, "queries/go/.note", "left out"],
    ["hidden-query", write, "queries/go/.test.scm", "left out"],
    ["note-beside-query", write, "queries/go/old-readme.txt", "left out"],
    // A language's queries are merged before its catalog entry, which names their commit.
    ["query-not-in-catalog", write, "queries/go/tags.scm", "left out"],
    ["extra-template", write, "crates/mara/templates/lean/rules/extra.dl", "refused"],
    ["changed-tests-query", write, "queries/rust/tests.scm", "embedded"],
    ["changed-tags-query", write, "queries/yaml/tags.scm", "embedded"],
    ["missing-tests-query", remove, "queries/rust/tests.scm", "refused"],
    ["missing-tags-query", remove, "queries/yaml/tags.scm", "refused"],
  ]) {
    await copy.blood(["--version"]);
    const restore = change(file);
    const other = new Copy(copy.scratch, id, copy.root);
    const actual = { workspace: await outcome(copy), copy: await outcome(other) };
    copy.row(`resources/${id}`, { workspace: expected, copy: expected }, actual);
    restore();
  }
  await copy.blood(["--version"]);
  // The generator refuses the links that a copy refuses.
  await refuses(
    "linked-source",
    () => {
      const [file, aside] = [copy.file("queries/rust"), copy.file("aside")];
      fs.renameSync(file, aside);
      fs.symlinkSync(aside, file);
      return () => {
        fs.unlinkSync(file);
        fs.renameSync(aside, file);
      };
    },
    "queries/rust is a link",
  );
}
