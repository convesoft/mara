// The documents of reference/markdown.mjs that no generator makes.

import fs from "node:fs";
import path from "node:path";
import { cases, SELF_COMMIT } from "../cases.mjs";
import { checkout, git } from "../support.mjs";

const MID = "01M7D8DZ2663WP3A037SR2HJH2";
const isDocument = (file) => file.endsWith(".md");

/** The examples in the tests of pulldown-cmark, at `parser`: all of CommonMark first, then its own. */
export function examples(parser) {
  const directory = path.join(parser, "tests/suite");
  const read = (file) =>
    [
      ...fs
        .readFileSync(path.join(directory, file), "utf8")
        .matchAll(/let original = r(#+)"([\s\S]*?)"\1;/g),
    ].map(([, , text]) => text);
  const specification = read("spec.rs");
  const own = fs
    .readdirSync(directory)
    .filter((file) => file !== "spec.rs")
    .sort()
    .flatMap(read);
  return { specification, own };
}

/** Every Markdown file that Git tracks here. */
export function committed() {
  const files = git("ls-files", "-z").toString().split("\0").filter(isDocument);
  return files.map((file) => fs.readFileSync(path.join(checkout, file)));
}

/** Every Markdown file of the release's own commit, from which the `self` cases take their project. */
export function released() {
  const tree = git("ls-tree", "-r", "-z", "--name-only", SELF_COMMIT);
  const files = tree.toString().split("\0").filter(isDocument);
  return files.map((file) => git("show", `${SELF_COMMIT}:${file}`));
}

/** Every document of the cases that compare whole executables, with the bytes that they give. */
export function references() {
  const texts = new Set();
  const visit = (value, name) => {
    if (typeof value === "string" || value instanceof Uint8Array) {
      if (isDocument(name)) texts.add(Buffer.from(value).toString("latin1"));
    } else if (isDocument(name) && value?.bytes !== undefined) visit(value.bytes, name);
    else if (value && typeof value === "object")
      for (const [key, each] of Object.entries(value)) visit(each, key);
  };
  cases.forEach((each) => visit(each, ""));
  return [...texts].map((text) => Buffer.from(text, "latin1"));
}

/** Each text as it is, which can mix line endings, and with every line ending. */
export function endings(texts) {
  return texts.flatMap((text) => {
    const given = text.toString("latin1");
    const lines = given.replaceAll("\r\n", "\n");
    const all = ["\n", "\r\n", "\r"].map((ending) => lines.replaceAll("\n", ending));
    return [...new Set([given, ...all])].map((each) => Buffer.from(each, "latin1"));
  });
}

/** Every scalar value beside each delimiter and in a label, and every named character reference. */
export function tables(parser) {
  const scalars = Array.from({ length: 0x110000 }, (_, scalar) => scalar)
    .filter((scalar) => scalar < 0xd800 || scalar > 0xdfff)
    .map((scalar) => String.fromCodePoint(scalar));
  const documents = [];
  for (let from = 0; from < scalars.length; from += 256)
    documents.push(
      scalars
        .slice(from, from + 256)
        .map((c) => `a*${c}b*${c}*c* _${c}_a ~${c}~a ${c}`)
        .join("\n\n"),
    );
  // Of these, a reference finds its definition only if both fold alike. 32 to a document.
  for (let from = 0x80; from < 0x1f000; from += 32) {
    const some = scalars
      .slice(from, from + 32)
      .filter((c) => c.toLowerCase() !== c || c.toUpperCase() !== c);
    if (some.length)
      documents.push(
        some
          .map((c) => `[${c.toUpperCase()}] [^${c.toLowerCase()}]\n\n[${c}]: /${c}\n\n[^${c}]: x\n`)
          .join("\n"),
      );
  }
  const source = fs.readFileSync(path.join(parser, "src/entities.rs"), "utf8");
  const names = [...source.matchAll(/^ {4}\(b"(\w+)"/gm)].map(([, name]) => name);
  const entities = names.map((name) => {
    const near = [
      name.slice(1),
      name.slice(0, -1),
      `${name}a`,
      name.toLowerCase(),
      name.toUpperCase(),
    ];
    return [name, ...near].map((each) => `&${each};`).join(" ");
  });
  return { documents: [...documents, ...entities], names: names.length };
}

const item = `<a id="${MID}"></a>\n\n## T\n\n| Type | Goal |\n| --- | --- |\n| ID | GOAL-T |\n\nBody.\n`;

/** Cases that once told two readers apart, or that no short random text reaches. */
export const HANDMADE = [
  // U+1DF95 folds to `ss` since Unicode 17, so both of these resolve.
  "[\u{1df95}] [SS]\n\n[ss]: /u\n",
  "[^\u{1df95}] [^ss]\n\n[^SS]: Note.\n",
  "[\u{1df95}]: /u 't'\n[^\u{1df95}]: Note.\n\n[ss] [ẞ][] [x][ß] [^ß]\n",
  // A label may have 999 characters, and a destination 32 open parentheses.
  ...[997, 998, 999, 1000, 1001].flatMap((size) => [
    `[${"a".repeat(size)}]\n\n[${"a".repeat(size)}]: /u\n`,
    `[${"é".repeat(size)}]\n\n[${"é".repeat(size)}]: /u\n`,
    `[${"a ".repeat(size / 2)}]: /u\n\n[${" a".repeat(size / 2)}]\n`,
  ]),
  ...[31, 32, 33, 34].flatMap((size) => [
    `[a](${"(".repeat(size)}${")".repeat(size)})`,
    `[a]: ${"(".repeat(size)}${")".repeat(size)}\n\n[a]\n`,
  ]),
  ...[62, 63, 64, 65].map((size) => `<a@${"b".repeat(size)}.c>`),
  ...[1, 2, 31, 32, 33].map((size) => `<${"a".repeat(size)}:x>`),
  ...["999999999", "1000000000", "0", "007"].map((number) => `${number}. a\n${number}) b\n`),
  ...[
    "#1114111",
    "#1114112",
    "#xD800",
    "#x10FFFF",
    "#x110000",
    "#12345678",
    "#x1234567",
    "#",
    "#x",
  ].map((name) => `&${name};`),
  `---\n${item}---\n\n${item}`,
  `\u{feff}---\ntitle: x\n---\n${item}`,
  `Before [it](#${MID}) <a id="${MID}"></a> after\n\n${item.slice(item.indexOf("##"))}`,
];

/** Documents on which a careless reader needs quadratic time, or a call for each level. */
export function hostile() {
  const many = (part, count) => part.repeat(count);
  return [
    `${many(">", 20_000)}${item}`,
    `${many("- ", 20_000)}x`,
    `${many("- ", 5_000)}x${many("\n", 20_000)}`,
    `${many("- ", 2_000)}\`\`\`${many("\n", 20_000)}`,
    many("[", 50_000) + many("](#x)", 1000),
    `${many("[", 20_000)}a${many("]", 20_000)}`,
    many("![[]()", 20_000),
    many("*a_ ", 20_000),
    `${many("*", 30_000)}a${many("*", 29_999)}`,
    many("a **b ", 20_000) + many("c* ", 20_000),
    Array.from({ length: 500 }, (_, index) => many("`", index + 1)).join(" "),
    many("<!-- a ", 10_000) +
      many("<?x ", 10_000) +
      many("<!X ", 10_000) +
      many("<![CDATA[", 10_000),
    many("<a b='", 20_000),
    many("[a](<b", 20_000) + many("[a](b 'c", 20_001),
    many("&amp", 40_000),
    many("\\", 80_001),
    Array.from({ length: 10_000 }, (_, index) => `[l${index}]: /u${index}\n`).join("") +
      many("[l1] ", 10_000),
    `[a]: /${many("u", 1000)}\n\n${many("[a]", 10_000)}`,
    `|${many("a|", 1000)}\n|${many("-|", 1000)}\n${many("|\n", 1000)}`,
    many("|a|b|\n|-|-|\n|c|\n\n", 5_000),
    Array.from({ length: 2_000 }, (_, index) => `[^${index}]: `).join("") + "x",
    `${Array.from({ length: 2_000 }, (_, index) => `[^${index}]: - `).join("")}x${many("\n", 8_000)}`,
    many("```x`a\r", 10_000),
    many(`<a id="${MID}"></a>`, 5_000),
    many(`${item}\n---\n\n`, 1_000),
    `<script>\n${many("</pre\n", 20_000)}`,
  ];
}
