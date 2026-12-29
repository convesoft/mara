// The files, syntax and projects that reference/code.mjs asks about. Everything random comes from the seed,
// so that a run can be repeated.
//
// The scan keeps state between the parts of a file: which ranges are open, which attributes and comments ran
// into each other, which tests a line already has. So the generated ranges start and end at few places, and
// the same places come back as comments, declarations, tests, modules and nodes that hide tests.

import fs from "node:fs";
import path from "node:path";
import { checkout, git } from "../support.mjs";

/** Mulberry32, with the choices that the generators make. */
class Random {
  constructor(seed, stream) {
    this.state = Math.imul(seed, 0x9e3779b1) ^ Math.imul(stream + 1, 0x85ebca6b);
  }
  below(limit) {
    this.state = (this.state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(this.state ^ (this.state >>> 15), 1 | this.state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) % limit;
  }
  chance(percent) {
    return this.below(100) < percent;
  }
  of(items) {
    return items[this.below(items.length)];
  }
  some(most, make) {
    return Array.from({ length: this.below(most + 1) }, make);
  }
}

/** The fixture grammars: module, whether the tags query is Mara's own, comment prefixes and file endings. */
export const LANGUAGES = {
  apex: ["apex", true, ["//", "*"], ["cls", "trigger"]],
  blood: ["blood", true, ["//", "///"], ["blood"]],
  css: ["css", true, ["/*", "/**", "*"], ["css"]],
  go: ["go", false, ["//"], ["go"]],
  html: ["html", true, ["<!--"], ["html"]],
  javascript: ["javascript", false, ["//", "*"], ["js", "mjs"]],
  lean: ["lean-lazy", true, ["--"], ["lean"]],
  postgres: ["postgres", true, ["--", "*"], ["sql"]],
  python: ["python", false, ["#"], ["py"]],
  rust: ["rust", false, ["//", "///", "*"], ["rs"]],
  shell: ["bash", true, ["#"], ["sh", "bats"]],
  typescript: ["typescript", false, ["//", "*"], ["ts", "mts"]],
  yaml: ["yaml", true, ["#"], ["yml", "yaml"]],
};
/** Every comment start of the languages, the longer of two after the shorter, and before it. */
const PREFIXES = [
  ["//", "///", "*"],
  ["/**", "/*", "*"],
  ["<!--"],
  ["--", "*"],
  ["#"],
  ["\\*"],
  ["//", "#", "/*", "<!--", "*", "é"],
];

/** Writes numbers of four bytes, the lowest first, and texts and lists after their length. */
class Writer {
  parts = [];
  number(number) {
    const bytes = Buffer.alloc(4);
    bytes.writeUInt32LE(number);
    this.parts.push(bytes);
    return this;
  }
  text(text) {
    const bytes = Buffer.from(text);
    this.number(bytes.length).parts.push(bytes);
    return this;
  }
  list(items, write) {
    this.number(items.length);
    items.forEach(write);
    return this;
  }
  texts(texts) {
    return this.list(texts, (text) => this.text(text));
  }
  range([start, end]) {
    return this.number(start).number(end);
  }
  ranges(ranges) {
    return this.list(ranges, (range) => this.range(range));
  }
  syntax(syntax) {
    const named = ({ name, range }) => this.text(name).range(range);
    this.ranges(syntax.comments).ranges(syntax.attributes);
    this.list(syntax.declarations, (each) => named(each).number(each.parent));
    this.list(syntax.tests, (each) => named(each).number(each.derived));
    this.ranges(syntax.excluded).list(syntax.namespaces, named);
    return this.list(syntax.modules, (each) => named(each).text(each.file));
  }
  done() {
    return Buffer.concat(this.parts);
  }
}

class Reader {
  at = 0;
  constructor(bytes) {
    this.bytes = bytes;
  }
  number() {
    this.at += 4;
    return this.bytes.readUInt32LE(this.at - 4);
  }
  text() {
    const length = this.number();
    this.at += length;
    return this.bytes.subarray(this.at - length, this.at);
  }
  list(read) {
    return Array.from({ length: this.number() }, read);
  }
  syntax() {
    const range = () => [this.number(), this.number()];
    const named = () => ({ name: this.text(), range: range() });
    return {
      comments: this.list(range),
      attributes: this.list(range),
      declarations: this.list(() => ({ ...named(), parent: this.number() })),
      tests: this.list(() => ({ ...named(), derived: this.number() })),
      excluded: this.list(range),
      namespaces: this.list(named),
      modules: this.list(() => ({ ...named(), file: this.text() })),
    };
  }
}

const scanRecord = (contents, prefixes, syntax) =>
  new Writer().text(contents).texts(prefixes).syntax(syntax).done();
const EMPTY = () => ({
  comments: [],
  attributes: [],
  declarations: [],
  tests: [],
  excluded: [],
  namespaces: [],
  modules: [],
});

/** Bytes that are no UTF-8. Decoded, the first ones would all read as the same character. */
const BROKEN = [[0xff], [0xfe], [0xe9], [0x80], [0xff, 0xfe], [0xc3], [0xed, 0xa0, 0x80]];

const crlf = (text) => text.replace(/\r?\n/g, "\r\n");

const IDS = ["REQ-A", "REQ-B", "REQ-LOGIN", "ADR-C", "GOAL-A", "A-1-B"];
const marker = (random) =>
  random.chance(70)
    ? `@mara ${random.of(["implements", "verifies", "refines", "nothing"])} ${random.of(IDS)}`
    : random.of([
        "@mara",
        "@mara ",
        "@maraimplements REQ-A",
        "@Mara implements REQ-A",
        "@mara implements",
        "@mara implements REQ-A REQ-B",
        "@mara implements REQ-A.",
        "@mara implements req-a",
        "@mara implements REQ",
        "@mara implements REQ-",
        "@mara implements -REQ-A",
        "@mara\timplements \t REQ-A \t",
        "@mara implements REQ-A\r",
        "@mara implements \r REQ-A",
        "@mara \r implements REQ-A \r \r",
        "@mara\rimplements REQ-A",
        "@mara impl\rements REQ-A",
        "@mara implements\u00a0REQ-A",
        "@mara implements REQ-A\u00a0",
        "@mara implements\fREQ-A",
        "@mara é REQ-A",
        "@mara implements REQ-É",
        "@mara implements REQ-A é",
        "é @mara implements REQ-A",
        "@mara implements REQ-A @mara verifies REQ-B",
        "@mara @mara implements REQ-A",
      ]);
const comment = (random) => {
  const text = random.chance(75) ? marker(random) : random.of(["", "x", "é", "why @mar", "TODO"]);
  const gap = random.of([" ", " ", " ", "", "\t", "  "]);
  return random.of([
    `//${gap}${text}`,
    `//${gap}${text}`,
    `///${gap}${text}`,
    `#${gap}${text}`,
    `--${gap}${text}`,
    `/*${gap}${text}${gap}*/`,
    `/**${gap}${text}*/`,
    `/*${gap}x\n *${gap}${text}\n${gap}*/`,
    `/**\n\t*${gap}${text}\n\n * ${marker(random)}\n */`,
    `/* ${text} */ /* ${marker(random)} */`,
    `/*/ ${text} */`,
    `<!--${gap}${text}${gap}-->`,
    `<!--\n${text}\n-->`,
    `\\* ${text}`,
  ]);
};

/** Files without syntax: lines of comments among text, as every language can hold them. */
function basic(random, count) {
  const line = () =>
    random.of(["", "", " ", "\t", "x ", "é", "s = '", "🦀 "]) +
    comment(random) +
    random.of(["", "", " ", "'", ` ${comment(random)}`, "é"]);
  const contents = () => {
    const feed = random.of(["\n", "\n", "\r\n", "\r", "\n\n"]);
    const text = random.some(6, line).join(feed) + random.of(["", feed, "\n", " "]);
    // Bytes that are no UTF-8, in or beside a marker.
    const bytes = Buffer.from(text);
    if (bytes.length && random.chance(8)) bytes[random.below(bytes.length)] = 0xc3;
    return bytes;
  };
  return Array.from({ length: count }, () => {
    const out = new Writer().text(contents()).texts(random.of(PREFIXES));
    if (random.chance(80)) out.number(0);
    else out.number(1).text(random.of(["", "its grammar stopped", "é"]));
    return out.done();
  });
}

const NAMES = ["a", "a", "b", "é", "", "a::b"];

/** Files as a grammar sees them: comments, attributes and nested nodes, with the ranges it could give. */
class Tree {
  constructor(random) {
    this.random = random;
    this.text = "";
    this.syntax = EMPTY();
    this.feed = random.of(["\n", "\n", "\r\n"]);
  }
  get at() {
    return Buffer.byteLength(this.text);
  }
  add(text) {
    this.text += text;
  }
  gap() {
    const { random, feed } = this;
    this.add(random.of([feed, feed, feed, feed + feed, `${feed} \t${feed}`, " ", "", `\f${feed}`]));
  }
  note(list, text) {
    const start = this.at;
    this.add(text);
    // A line comment can hold its line's end.
    if (this.random.chance(10)) this.add(this.feed);
    this.syntax[list].push([start, this.at]);
  }
  lead(indent) {
    const { random } = this;
    for (let left = random.below(4); left > 0; left -= 1) {
      this.add(indent);
      if (random.chance(65)) this.note("comments", comment(random).replaceAll("\n", this.feed));
      else this.note("attributes", random.of(["#[a]", "@A", "[x]", "#[é(\n)]"]));
      this.gap();
    }
  }
  block(depth, parent) {
    const { random } = this;
    const indent = random.chance(85) ? "  ".repeat(depth) : random.of(["", "\t", " "]);
    const outside = this.at;
    this.lead(indent);
    this.add(indent);
    const line = this.at;
    this.add(random.of(["", "", "", "pub ", "é "]));
    const start = this.at;
    this.add(`fn ${random.of(["f", "é"])} {`);
    for (let left = depth < 4 ? random.below(3) : 0; left > 0; left -= 1) {
      this.gap();
      this.block(depth + 1, start);
    }
    this.gap();
    // Comments at the end of a node belong to what follows them, by their column.
    if (random.chance(40)) this.lead(random.of([indent, `${indent}  `, ""]));
    if (random.chance(70)) this.add(`${indent}}`);
    const from = random.chance(75) ? start : random.of([outside, line]);
    const spill = random.chance(80) ? 0 : random.below(12);
    this.declare([from, this.at + spill], [parent, line, start, outside]);
    this.gap();
  }
  declare(range, starts) {
    const { random, syntax } = this;
    const parent = () => (random.chance(30) ? 0 : random.of(starts) + 1);
    const name = () => random.of(NAMES);
    if (random.chance(85)) syntax.declarations.push({ name: name(), range, parent: parent() });
    if (random.chance(15)) syntax.declarations.push({ name: name(), range, parent: parent() });
    if (random.chance(10))
      syntax.declarations.push({ name: name(), range: [starts[2], range[1]], parent: parent() });
    for (let left = random.chance(30) ? 1 + random.below(3) : 0; left > 0; left -= 1)
      syntax.tests.push({ name: name(), range, derived: random.below(2) });
    if (random.chance(25)) syntax.namespaces.push({ name: name(), range });
    if (random.chance(6)) syntax.excluded.push(range);
    if (random.chance(12)) syntax.modules.push({ name: name(), range, file: name() });
  }
}

function trees(random, count) {
  return Array.from({ length: count }, () => {
    const tree = new Tree(random);
    for (let left = 1 + random.below(3); left > 0; left -= 1) tree.block(0, 0);
    if (random.chance(20)) tree.text = tree.text.trimEnd();
    for (const list of Object.values(tree.syntax))
      if (random.chance(20)) list.sort(() => random.below(3) - 1);
    return scanRecord(tree.text, random.of(PREFIXES), tree.syntax);
  });
}

/** `most` ranges between few places of `size` bytes: equal, nested, overlapping, empty and past the end. */
function placed(random, size, places) {
  const place = () => {
    if (random.chance(3)) return size + random.below(4);
    return random.chance(1) ? 0xffffffff : random.of(places);
  };
  return () => {
    const [one, other] = [place(), place()];
    return one <= other || random.chance(4) ? [one, other] : [other, one];
  };
}

/** Syntax that no grammar would give, over text of blanks, comments and markers. */
function tangles(random, count) {
  const token = () =>
    random.of([
      "\n",
      "\n",
      "\n",
      " ",
      "  ",
      "\t",
      "\r\n",
      "\f",
      "x",
      "é",
      "}",
      "#[a]",
      `// ${marker(random)}`,
      `/* ${marker(random)} */`,
      ` * ${marker(random)}`,
      "//",
      "/*",
      "*/",
    ]);
  return Array.from({ length: count }, () => {
    const places = [0];
    let text = "";
    for (let left = 1 + random.below(14); left > 0; left -= 1) {
      text += token();
      places.push(Buffer.byteLength(text));
    }
    const size = Buffer.byteLength(text);
    if (random.chance(20)) places.push(random.below(size + 1));
    const range = placed(random, size, places);
    const named = () => ({ name: random.of(NAMES), range: range() });
    const syntax = {
      comments: random.some(5, range),
      attributes: random.some(3, range),
      declarations: random.some(6, () => ({
        ...named(),
        parent: random.chance(40) ? 0 : random.of(places) + 1,
      })),
      tests: random.some(5, () => ({ ...named(), derived: random.below(2) })),
      excluded: random.chance(40) ? random.some(2, range) : [],
      namespaces: random.some(3, named),
      modules: random.some(2, () => ({ ...named(), file: random.of(NAMES) })),
    };
    // What a grammar finds twice: the same range in another list, or in the same list again.
    const all = [...syntax.declarations, ...syntax.tests, ...syntax.namespaces, ...syntax.modules];
    for (const each of all) if (random.chance(35)) each.range = random.of(all).range;
    return scanRecord(text, random.of(PREFIXES), syntax);
  });
}

/** What the grammars found in real files, with a range moved, dropped, doubled or put in another list. */
function moved(random, count, found) {
  const small = found.filter((bytes) => bytes.length < 3000);
  return Array.from({ length: count }, () => {
    const reader = new Reader(random.of(small));
    const contents = reader.text();
    const prefixes = reader.list(() => reader.text());
    const syntax = reader.syntax();
    const named = ["declarations", "tests", "namespaces", "modules"];
    for (let left = 1 + random.below(3); left > 0; left -= 1) {
      const list = syntax[random.of(Object.keys(syntax))];
      if (!list.length) continue;
      const at = random.below(list.length);
      const range = list[at].range ?? list[at];
      const change = random.below(5);
      if (change === 0) list.splice(at, 1);
      else if (change === 1) list.push(list[at]);
      else if (change === 2) range[1] = random.below(contents.length + 2);
      else if (change === 3) range[0] = Math.max(0, range[0] - random.below(9));
      else {
        const into = random.of(named);
        const extra = { parent: random.below(2) * (range[0] + 1), derived: 0, file: "f" };
        syntax[into].push({ name: "moved", range: [...range], ...extra });
      }
    }
    return scanRecord(contents, prefixes, syntax);
  });
}

/** Tests whose nodes end before their bodies, as Bats tests do in a grammar of Bash. */
function bodies(random, count) {
  const line = () =>
    random.of(["", "", " ", "  ", "\t"]) +
    random.of(["@test x {", "@test {", "}", "} x", "}}", "x", "", " ", "é", "\f", "@test"]);
  return Array.from({ length: count }, () => {
    const feed = random.of(["\n", "\n", "\r\n"]);
    const text = `${random.some(9, line).join(feed)}${random.of(["", feed])}`;
    const places = (pattern) =>
      [...text.matchAll(pattern)].map(({ 0: { length }, index }) => {
        const start = Buffer.byteLength(text.slice(0, index));
        return [start, start + length];
      });
    const size = Buffer.byteLength(text);
    const any = () => {
      const start = random.below(size + 1);
      return [start, start + random.below(Math.min(4, size - start + 1))];
    };
    const [words, ends] = [places(/@test/g), places(/\}/g)];
    const opened = words.filter(() => random.chance(85));
    if (random.chance(15)) opened.push(any());
    const closes = ends.filter(() => random.chance(85));
    if (random.chance(20)) closes.push(any());
    const nodes = [...words, ...random.some(3, any)];
    if (random.chance(20)) opened.reverse();
    return new Writer().text(text).ranges(opened).ranges(closes).ranges(nodes).done();
  });
}

const KINDS = ["goal", "requirement", "decision"];

/** Projects of a few files with a schema and items, and a rename in them. */
function projects(random, count) {
  const types = () => KINDS.filter(() => random.chance(50));
  const schema = () => {
    const kinds = KINDS.map((kind) => `[types.${kind}]\nid_prefix = "${kind.toUpperCase()}-"\n`);
    const names = ["implements", "verifies", "refines"].filter(() => random.chance(80));
    // More relations than a message lists.
    if (random.chance(10)) for (let at = 0; at < 9 + random.below(3); at += 1) names.push(`r${at}`);
    const relations = names.map((name) => {
      const from = [`goal = ["goal"]`];
      const to = types();
      if (to.length && random.chance(80)) from.push(`code = ${JSON.stringify(to)}`);
      return `[relations.${name}]\ninverse = "${name}_of"\ntargets = { ${from.join(", ")} }\n`;
    });
    return `format_version = 1\nstatuses = ["draft"]\n${kinds.join("")}${relations.join("")}`;
  };
  return Array.from({ length: count }, () => {
    const paths = ["b", "a", "a/b", "a.b", "é", "B"].filter(() => random.chance(60));
    const out = new Writer();
    out.list(paths, (name) => {
      const feed = random.of(["\n", "\r\n"]);
      const broken = () => Buffer.from(random.chance(15) ? random.of(BROKEN) : []);
      const lines = random.some(4, () => [
        broken(),
        Buffer.from(`${random.of(["", " ", "x "])}// ${marker(random)}${feed}`),
        broken(),
      ]);
      out.text(name).number(random.below(2));
      out.text(Buffer.concat(lines.flat())).texts(["//"]);
      if (random.chance(80)) out.number(0);
      else out.number(1).text("why");
    });
    out.list(
      random.some(3, () => random.below(4)),
      (line) => out.number(line).text(`m${random.below(9)}`),
    );
    if (random.chance(10)) out.number(0);
    else out.number(1).text(schema());
    out.list(
      random.some(6, () => random.of(KINDS)),
      (kind) =>
        out
          .text(kind)
          .texts(random.chance(90) ? [random.of(IDS)] : random.some(3, () => random.of(IDS))),
    );
    out.text(random.of(IDS)).text(random.of(["REQ-NEW", "REQ-NEW", "A-B", ...IDS, "bad", ""]));
    return out.done();
  });
}

/** The source of the Rust string literals of several lines in `text`: the examples of a test. */
function literals(text) {
  const raw = [...text.matchAll(/\br(#*)"([^]*?)"\1/g)].map((found) => found[2]);
  const plain = [...text.matchAll(/(?<![\w#'\\])"((?:[^"\\]|\\[^])*)"/g)].map(([, body]) =>
    body.replace(/\\(\n\s*|.)/g, (_, escaped) => {
      if (escaped[0] === "\n") return "";
      return { n: "\n", t: "\t", r: "\r" }[escaped] ?? escaped;
    }),
  );
  return [...raw, ...plain].filter((source) => source.trim().includes("\n"));
}

/** `text` with a few of its lines moved, dropped, doubled, indented, or with others between them. */
function edited(random, text) {
  const lines = text.split("\n");
  for (let left = 1 + random.below(4); left > 0; left -= 1) {
    const at = random.below(lines.length);
    const line = lines[at];
    const change = random.below(7);
    if (change === 0) lines.splice(at, 1);
    else if (change === 1) lines.splice(random.below(lines.length + 1), 0, line);
    else if (change === 2) lines.splice(at, 0, random.of(["", " ", "\t\f", "é"]));
    else if (change === 3) lines[at] = `  ${line}`;
    else if (change === 4) lines[at] = `${line} ${comment(random)}`;
    else lines.splice(at, 0, line.match(/^\s*/)[0] + comment(random));
    if (!lines.length) lines.push("");
  }
  const all = lines.join("\n");
  const bytes = Buffer.from(
    random.of([all, all, crlf(all), all.trimEnd(), all.replaceAll("a", "é")]),
  );
  if (bytes.length && random.chance(8))
    bytes[random.below(bytes.length)] = random.of([0xff, 0xfe, 0xc3]);
  return bytes;
}

/**
 * What the grammars read, for `oracle events`: for each language, the files of this repository in it, the
 * examples of the tests of code markers, and `count` edited ones in all.
 */
export function sources(seed, count) {
  const random = new Random(seed, 0);
  const read = (name) => fs.readFileSync(path.join(checkout, name), "utf8");
  const names = git("ls-files", "-z").toString().split("\0").filter(Boolean);
  const tests = names.filter((name) =>
    /^crates\/(mara\/tests\/code|mara-engine\/src\/code)\//.test(name),
  );
  const examples = [
    ...new Set(
      tests.filter((name) => name.endsWith(".rs")).flatMap((name) => literals(read(name))),
    ),
  ]
    .filter((text) => text.length < 6000)
    .sort();
  const share = Math.ceil(count / Object.keys(LANGUAGES).length);
  const fixtures = "crates/mara/tests/fixtures/grammars";
  return Object.entries(LANGUAGES).map(([language, [module, own, prefixes, endings]]) => {
    const files = names
      .filter((name) => endings.includes(name.split(".").at(-1)))
      .map((name) => read(name));
    const small = [...files.filter((text) => text.length < 4000), ...examples];
    const tags = own ? `queries/${language}/tags.scm` : `${fixtures}/${language}/tags.scm`;
    const query = `queries/${language}/tests.scm`;
    const place = (name) => path.join(checkout, name);
    return {
      language,
      prefixes,
      wasm: place(`${fixtures}/${language}/tree-sitter-${module}.wasm`),
      tags: place(tags),
      tests: names.includes(query) ? place(query) : "",
      groups: {
        files,
        examples,
        edited: Array.from({ length: share }, () => edited(random, random.of(small))),
      },
    };
  });
}

/** The input of `oracle events`. */
export function sourcesRecord(all) {
  const out = new Writer();
  out.list(all, ({ language, wasm, tags, tests, prefixes, groups }) => {
    out.text(language).text(wasm).text(tags).text(tests).texts(prefixes);
    out.texts(Object.values(groups).flat());
  });
  return out.done();
}

/** The answer of `oracle events`, a list of texts. */
export function parts(bytes) {
  const reader = new Reader(bytes);
  const all = [];
  while (reader.at < bytes.length) all.push(reader.text());
  if (reader.at !== bytes.length)
    throw new Error("the answer of `oracle events` ends within a text");
  return all;
}

/** The generated records of each group, `count` in all: `{ name, kind, records }`. `found` is real syntax. */
export function groups(seed, count, found) {
  const share = (percent) => Math.ceil((count * percent) / 100);
  const random = (stream) => new Random(seed, stream);
  return [
    { name: "basic", kind: "b", records: basic(random(1), share(20)) },
    { name: "trees", kind: "s", records: trees(random(2), share(25)) },
    { name: "tangles", kind: "s", records: tangles(random(3), share(30)) },
    { name: "moved", kind: "s", records: moved(random(4), share(10), found) },
    { name: "bodies", kind: "e", records: bodies(random(5), share(10)) },
    { name: "projects", kind: "l", records: projects(random(6), share(5)) },
  ];
}
