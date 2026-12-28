// The documents, patterns and URLs that reference/toml.mjs asks about. Everything random comes from the
// seed, so that a run can be repeated.
//
// A reader keeps state between the parts of a document: which tables a header or a dotted key made, which
// keys are taken, which names were declared. So the same key, header or name comes back here in every state,
// from small sets of names, beside documents that differ in their text.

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
  some(items, most) {
    return Array.from({ length: this.below(most + 1) }, () => this.of(items));
  }
  shuffled(items) {
    const all = [...items];
    for (let at = all.length - 1; at > 0; at -= 1) {
      const other = this.below(at + 1);
      [all[at], all[other]] = [all[other], all[at]];
    }
    return all;
  }
}

const BOM = "\ufeff";
const crlf = (text) => text.replace(/\r?\n/g, "\r\n");

/** The TOML files of this repository, its templates among them, and the examples of its documents. */
function files() {
  const listed = git("ls-files", "-z", "*.toml", "Cargo.lock", "docs/*.md", "docs/**/*.md");
  const names = listed.toString().split("\0").filter(Boolean);
  return names
    .flatMap((name) => {
      const text = fs.readFileSync(path.join(checkout, name), "utf8");
      return name.endsWith(".md")
        ? [...text.matchAll(/^```toml\n(.*?)^```/gms)].map(([, example]) => example)
        : [text];
    })
    .flatMap((text) => [text, crlf(text), BOM + text, text.trimEnd()]);
}

const lines = (...all) => all.map((line) => `${line}\n`);
const values = (text) => text.split(" ").map((value) => `a = ${value}\n`);

/** Valid and invalid forms in the manner of the toml-test suite, by the rule of TOML that they are about. */
const FORMS = [
  // Keys.
  ['a = 1\n"a b" = 2\n\'c.d\' = 3\n"" = 4\n', "a.b.c = 1\na.b.d = 2\na . \"x y\" . 'z' = 3\n"],
  ['"\\u0061" = 1\na = 2\n', '"a\\tb" = 1\n"\\x41" = 2\n"\\e" = 3\n"\\U0001F600" = 4\n'],
  lines("1 = 1\n1.2 = 3\n-_- = 4", "é = 1", "a.é = 1", "a b = 1", "a. = 1", ".a = 1", "a..b = 1"),
  lines("= 1", "a", "a = ", "a = = 1", '"""a""" = 1', "'''a''' = 1", '"a\nb" = 1', 'a."b\\q" = 1'),
  lines("'é' = 1\n\"\\u00e9\" = 2", 'z = 1\na = 2\nB = 3\n"é" = 4\n_ = 5', "a+b = 1", "a#b = 1"),
  ["a.b", "a .", "a. #c\n", "a = 1 b = 2\n", 'a = 1\n"\\q" = 2\nb\n', "a = 1\ra = 2\n"],
  // Tables.
  lines(
    "[a]\nx = 1\n[a.b]\ny = 2\n[c]",
    "[a.b.c]\nx = 1\n[a]\ny = 2\n[a.b]\nz = 3",
    "[ a . 'b' ]  # c",
  ),
  lines("[a]]", "[a", "[]", "[.a]", "[a.]", "[a..b]", "[a] b = 1", "[a\n[b", "[\nb", "[a = 1", "]"),
  lines('["é"]\nx = 1\n[a."é".b]', "[a]#c\n[b]\t", "[1]\n[1.2]", "[ # c\nb", "[\x01\nb"),
  lines("[[a]\n", "[[a] ]", "[[a", "[ [a]]", "[[a]]]", "[[]]", "[[a]] x", "[[ a . b ]] # é"),
  // Inline tables.
  lines(
    "a = { b = 1, c.d = 2, c.e = 3 }",
    "a = { b = 1, }",
    "a = {\n  b = 1, # c\n  # d\n  c = [1,\n 2],\n}",
  ),
  lines(
    "a = { , }",
    "a = { b = 1 c = 2 }",
    "a = { b }",
    "a = { b = }",
    "a = { = 1 }",
    "a = { b = 1,, c = 2 }",
  ),
  lines(
    "a = { b = 1",
    "a = { b",
    "a = }",
    "a = { [ }",
    "a = { b [1] }",
    "a = { b = ] }",
    "a = { b = 1 ] }",
  ),
  lines(
    "a = { b = 1 = 2 }",
    "a = { b {} }",
    "a = { {} }",
    "a = { .b = 1 }",
    "a = { b = 1 .c = 2 }",
  ),
  lines("a = { b 1 }", "a = { 'x' = \"é\", y = 1 }\nb = 2", "a = {b=1}{", "a = { b == 1 }"),
  // Arrays.
  lines(
    "a = [1, 'x', [2.5], {b = 1}]",
    "a = [\n  # c\n  1, # d\n\n  2\n  , 3,\n]",
    "a = [,]",
    "a = [1,,2]",
  ),
  lines(
    "a = [1 2]",
    "a = [1 'x']",
    "a = [1",
    "a = [",
    "a = ]",
    "a = [1 = 2]",
    "a = [}",
    "a = [1 }",
  ),
  lines(
    "a = [1 {}]",
    "a = [1 [2]]",
    "a = [1], 2",
    "a = [1]]",
    "a = ['é', \"é\", 1x]",
    "a = [x = 1]",
  ),
  lines('a = ["x",\n"y"\n"z"]', "a = [1, 2] # t\nb = [[], [[]]]", "a = ['a\n']"),
  // Strings.
  lines(
    'a = "é\\n\\"x\\\\"',
    "a = 'C:\\x'",
    'a = """\nx\n  y"""',
    'a = """x\\\n   \n  y"""',
    'a = """a""b"""""',
  ),
  lines(
    "a = '''\nx''y'''''",
    "a = ''''''\nb = \"\"\"\"\"\"\nc = ''\nd = \"\"",
    'a = "x',
    "a = 'x",
    'a = """x',
  ),
  lines(
    "a = '''x",
    'a = "\\q"',
    'a = "\\u12"',
    'a = "\\uD800"',
    'a = "\\U00110000"',
    'a = "\\x4"',
    'a = "é\\é"',
  ),
  lines(
    'a = "\t"',
    'a = "\x01\x02x"',
    "a = '\x7f'",
    'a = """\x00"""',
    "a = '''\x1f'''",
    'a = "\\\n"',
  ),
  lines(
    'a = """\\ x"""',
    'a = """\\  """',
    'a = "abc\\"',
    "a = x",
    "a = x'",
    'a = x"',
    'a = x"""',
    "a = x'''",
  ),
  lines("a = 'x'y", 'a = "x" "y"', "a = é", "a = '", "a = ''''", 'a = """""', "a = '''''"),
  lines(
    'a = """\\\n\n  \t\n"""',
    'a = "\u2028\ufeff\u{1f600}"\nb = é',
    'a = "\\e\\x00\\x7F"',
    "a = '''\n\nx\n'''",
  ),
  // Numbers and booleans.
  values(
    "0 +0 -0 1 +99 -17 1_000 1__0 _1 1_ 00 01 +01 -01 0x 0xDEAD_beef 0xg 0x_1 0x1_ 0X1 0o17 0o8 0O1",
  ),
  values("0b101 0b2 0B1 0d1 0D1 +0x1 -0b1 0x+1 0x-é 9223372036854775807 9223372036854775808"),
  values("-9223372036854775808 -9223372036854775809 99999999999999999999999999 0xffffffffffffffff"),
  values(
    "0x7fffffffffffffff 0o777777777777777777777 1.0 +1.5 -0.0 1. .5 +.5 1.e1 1e1 1E+1 1e-1 1e 1e+",
  ),
  values(
    "1.5e 01.5 1_0.0_1 1._1 1_.1 1e1_0 1e_1 1.1.1 1e400 -1e400 inf +inf -inf nan +nan -nan Inf NaN",
  ),
  values(
    "infx +infx ++1 +-1 + - +x 1_a 1a 1_0-5 1-2 1é 1_é true True false FALSE truex t f i n . .. 1,2",
  ),
  values("1.0f 0xé 0_1 0e0 0.0e0 -0x -_1 1_e1"),
  lines(
    "a = 1 2",
    "a = true x",
    "a = 0x1 2",
    "a = +1 2",
    "a = 0 1",
    "a = 1.5 x",
    "a = x y.z",
    "a = 1 .2",
    "a = 1 # é",
  ),
  // Dates and times.
  values(
    "1979-05-27 1979-05-27T07:32:00Z 1979-05-27t07:32z 1979-05-27T07:32:00.1234567891+23:59 07:32",
  ),
  values(
    "07:32:00 07:32:00.10 0000-01-01 1979-02-29 2000-02-29 1900-02-29 1979-13-01 1979-00-01 1979-04-31",
  ),
  values(
    "1979-1-1 79-01-01 1979-05 1979-05- 1979-05-27T 1979-05-27T7:32 24:00 23:60 23:59:60 23:59:61",
  ),
  values(
    "23:59:5 23:59: 23:59:59. 1979-05-27T07:32:00+24:00 1979-05-27T07:32:00+07 1979-05-27T07:32:00+07:60",
  ),
  values(
    "1979-05-27T07:32:00x 07:32:00Z 1979-05-27x 1979_05-27 +07:32 -1979-05-27 1979-05-27T07:32:00-00:00",
  ),
  values(
    "1979-05-27T07:32:00-00:30 1979-05-27T07:32:00.000 1979-05-27T07:32Zx 12345-01-01 1979:05 0- 1-é",
  ),
  lines(
    "a = 1979-05-27 07:32:00.5-07:00",
    "a = 1979-05-27 ",
    "a = 1979-05-27  07:32",
    "a = 1979-05-27 x",
  ),
  // Comments, white space and line ends.
  [
    "# é\na = 1 # x\n#\n",
    "# \x01\na = 1\n",
    "a = 1 # \x7f\n",
    "# é \x00\n",
    "#\tx\n",
    "# c",
    " # c\n\t# d\n [a] # e\n",
  ],
  [
    "\n\n  \t\n#x\n\na = 1\n",
    "a = 1 # c\rb = 2\n",
    "a = 1\r",
    "\r",
    "a = 1\r\r\nb = 2\n",
    "",
    " ",
    "\n",
  ],
  // Which of several errors comes first.
  lines(
    "x = 1\nx = 2\ny",
    'a = "\\q"\nb = 1 2 3 [',
    "a = 01\n# \x01",
    "x = '1'\nx = \"\\q\"\nx = 1",
  ),
  lines(
    'a = [01, "\\q"]\na = 1',
    "[a]\nx = 01\n[a]",
    "[a]\n[a]\nx = 01",
    "[a.b]\nx = 1\n[a.b]\ny = = 1",
  ),
  lines(
    "a = { b = 01, b = 1 }\n[c",
    "[[a]]\nx = 01\n[a",
    'a.b = 1\na = "\\q"',
    'a = 1\na.b = "\\q"',
  ),
  lines(
    'a = 1\na."\\q" = 1',
    "a = 1\n[a.b]\nc = 01",
    "\n\n\nx = 1x\n\n\ny = é é\n]",
    "a = 1\n[[a]]\nx = 1\nx = 2",
  ),
].flat();

/** Bytes that are not UTF-8, also in and after other characters. */
const NOT_TEXT = [
  "a = '\xff'\n",
  "\xff",
  "a = 1\n# \xe2\x82\n",
  "a = '\xe2\x82",
  "a = '\xed\xa0\x80'\n",
  "a = '\xf0\x9f\x98'\n",
  "a = \xc0\x80\n",
  `${"x".repeat(70)} = 1\n# \xe2\x28\xa1\n`,
  `${"x".repeat(62)}\xe2\x82\xac = '\xf5'\n`,
  "\xc3\xa9 = 1\x80",
  "a = 1 =\n\xff",
  "\xef\xbb",
  "\xf4\x90\x80\x80",
].map((text) => Buffer.from(text, "latin1"));

/** Each form with every line end, without the last one, after a byte order mark and after other text. */
const forms = () => [
  ...FORMS.flatMap((text) => [
    text,
    crlf(text),
    text.replace(/\n$/, ""),
    BOM + text,
    text.replaceAll("\n", "\r"),
    `# é𝄞\n"ü" = '€' # é\n${text}`,
    `[t]\n${text}`,
  ]),
  ...NOT_TEXT,
];

/** Statements over the same few keys. Any of them can find a table that any other one made. */
const STATEMENTS = [
  ["[a]", "[b]", "[a.b]", "[a.b.c]", "[[a]]", "[[a.b]]", "[ 'a' . \"b\" ]", "[[a.b.c]]"],
  [
    "a = 1",
    "b = 1",
    "b.c = 1",
    "b.d = 1",
    "a.b = 1",
    "a.b.c = 1",
    "a.c = 1",
    '"\\u0061" = 1',
    "'a'.\"b\".d = 1",
  ],
  ["a = {}", "a = {b = {}}", "a = {b.c = 1}", "a = {b.c = 1, b.d = 2}", "a = {b.c = 1, b = 2}"],
  ["a = []", "a = [{}]", "a = [{b = 1}, {b.c = 1}]", "a.b = {c = 1}", "a = {b = 1, b.c = 1}"],
].flat();

/** Those that a fourth statement can still find in another state. */
const LASTING = [
  "[a]",
  "[a.b]",
  "[a.b.c]",
  "[[a]]",
  "[[a.b]]",
  "b.c = 1",
  "b.d = 1",
  "a.b.c = 1",
  "b = {}",
];

/** All sequences of up to three statements, those of four lasting ones, and `count` longer ones. */
function states(random, count) {
  const longer = (sequences, statements) =>
    sequences.flatMap((before) => statements.map((each) => [...before, each]));
  const one = longer([[]], STATEMENTS);
  const two = longer(one, STATEMENTS);
  const pairs = longer(longer([[]], LASTING), LASTING);
  const all = [
    ...one,
    ...two,
    ...longer(two, STATEMENTS),
    ...longer(longer(pairs, LASTING), LASTING),
  ];
  for (let at = 0; at < count; at += 1)
    all.push(Array.from({ length: 4 + random.below(6) }, () => random.of(STATEMENTS)));
  return all.map((each) => `${each.join("\n")}\n`);
}

/** Documents around the sizes at which a table, a sort or the depth limit changes its method. */
function sizes() {
  const all = [];
  const around = [1, 2, 14, 15, 16, 17, 18, 30, 31, 32, 33, 255, 256, 257, 258, 520];
  for (const count of around) {
    for (const step of [1, 7]) {
      const keys = Array.from({ length: count }, (_, at) => `k${(at * step) % count}`);
      if (new Set(keys).size !== count) continue;
      const text = keys.map((key, at) => `${key} = ${at}\n`).join("");
      all.push(text, `[t]\n${text}[t.k0.x]\n`, `[t]\n${text}[t.new]\n`);
      // Each key again, or as a table, once the table has grown to this size.
      for (const key of new Set([keys[0], keys[count >> 1], keys[count - 1]]))
        all.push(
          `${text}${key} = 1\n`,
          `${text}${key}.x = 1\n`,
          `t = {${keys.join("=1,")}=1,${key}=2}\n`,
        );
      const names = keys.map((key) => `'${key}'`);
      const head = 'format_version = 1\nstatuses = ["a"]\n';
      all.push(
        `format_version = 1\nstatuses = [${names}, ${names[0]}, 'A', ${names[count - 1]}]\n`,
      );
      // More problems on one line and in one file than a sort takes in one step.
      all.push(
        `${head}[relations.r]\ninverse = 'i'\ndescription = 'd'\ntargets = {${keys.map((key) => `${key} = [${key === "k0" ? "" : `'${key}', '${key}'`}]`)}}\n`,
      );
      all.push(head + keys.map((key) => `[relations.${key}]\ninverse = 'i'\n`).join(""));
      all.push(head + keys.map((key) => `[types.${key}.fields.id]\n`).join(""));
      all.push(
        `format_version = 1\n[rules]\nprograms = [${names}]\n${keys.map((key) => `[queries.${key}]\nprogram = '${key}'\n[gates.${key}]\nsubjects = [${names[0]}, ${names[0]}]\n`).join("")}`,
      );
      all.push(
        `format_version = 1\n[code]\nformat_version = 1\n${keys
          .map(
            (key) =>
              `[code.languages.${key}]\ninclude = [${names[0]}]\ncomment_prefixes = [${names}, ${names[0]}]\n`,
          )
          .slice(0, 20)
          .join("")}`,
      );
    }
  }
  const nested = (count, open, close) => `a = ${open.repeat(count)}1${close.repeat(count)}\n`;
  for (const count of [2, 63, 64, 65, 78, 79, 80, 81, 82, 200, 5000]) {
    const key = Array.from({ length: count }, () => "a").join(".");
    all.push(nested(count, "[", "]"), nested(count, "{a=", "}"), nested(count, "[{a=", "}]"));
    all.push("a = ".concat("[".repeat(count)), "a = ".concat("{a=".repeat(count), "\n"));
    all.push(`${key} = 1\n`, `[${key}]\nx = 1\n`, `[[${key}]]\n`, `a = {${key} = 1}\n`);
  }
  const long = Array.from({ length: 60 }, () => "a").join(".");
  all.push(`a = ${`{${long}=`.repeat(40)}1${"}".repeat(40)}\n`);
  return all;
}

const HEX = "ab".repeat(32);
const COMMIT = "0a".repeat(20);

/** What stands in place of any value: other types, empty and blank text, text beyond ASCII. */
const OTHERS = [
  1,
  0,
  -1,
  true,
  false,
  "",
  " ",
  "\u00a0\u3000",
  "\u200b",
  "x",
  "a\tb",
  "é\n",
  "q\"\\'",
  [],
  {},
]
  .concat([["x", "x"], ["x", 1, ""], { x: 1 }, 1.5, [["x"]], [{}]])
  .concat(
    ["1979-05-27", "07:32", "0x1F", "+1", "1_0", "99999999999999999999", "0b1"].map((raw) => ({
      raw,
    })),
  );
const NAMES = [
  "a",
  "b",
  "c",
  "a-b",
  "a_b",
  "code",
  "A",
  "a b",
  "",
  "é",
  "id",
  "type",
  "status",
  "a.b",
  "1",
  "-a",
  "a_",
  "a--b",
];
const PLAIN = NAMES.slice(0, 6);
const PATHS = [
  "r/a.dl",
  "r/b.dl",
  "r/*.dl",
  "a.dl",
  "**/*.dl",
  "r/?.dl",
  "é.dl",
  "./a",
  "/a",
  "a//b",
  "a/..",
  "a/",
];

/** Makes the configurations and schemas, right and wrong, as nested objects. */
class Model {
  constructor(random) {
    this.random = random;
    // How often a value is not what it should be: some files are right, and some have many errors.
    this.wrong = random.of([0, 0, 3, 10, 30]);
  }
  value(...right) {
    const { random } = this;
    return random.chance(this.wrong) ? random.of(OTHERS) : random.of(right);
  }
  /** An object with most of the `settings`, in any order, and now and then another key. */
  table(settings) {
    const { random } = this;
    const held = Object.entries(settings).filter(() => !random.chance(this.wrong));
    if (random.chance(this.wrong))
      held.push([random.of(["extra", "é", "name", "format_version"]), this.value(1, 2)]);
    return Object.fromEntries(random.shuffled(held));
  }
  name() {
    return this.random.of(this.random.chance(this.wrong) ? NAMES : PLAIN);
  }
  named(most, make) {
    const count = this.random.below(most + 1);
    return Object.fromEntries(Array.from({ length: count }, () => [this.name(), make()]));
  }
  list(from, least = 1) {
    const { random } = this;
    if (random.chance(this.wrong)) return random.some([...from, ...OTHERS], 4);
    return random.shuffled(from).slice(0, least + random.below(3));
  }
  /** Mostly 1, also when it is written otherwise. */
  version() {
    return this.value(
      1,
      1,
      1,
      1,
      1,
      1,
      { raw: "0x1" },
      { raw: "+1" },
      this.wrong ? this.random.of([2, 0, "1"]) : 1,
    );
  }
  configuration() {
    const { random } = this;
    const paths = PATHS.slice(0, 7);
    const mixed = (least) => this.list(random.chance(this.wrong) ? PATHS : paths, least);
    const checksum = () =>
      this.value(
        `blake3:${HEX}`,
        `blake3:${"cd".repeat(32)}`,
        this.wrong ? `blake3:${HEX.toUpperCase()}` : `blake3:${HEX}`,
      );
    const language = () =>
      this.table({
        include: mixed(0),
        comment_prefixes: this.list(["//", "#", "--", "*"]),
        ...(random.chance(60) && {
          grammar: this.value(
            this.table({
              version: this.value("0.24.2", "1", "v1+x_y-z", this.wrong ? ".1" : "2"),
              checksum: checksum(),
              ...(random.chance(50) && {
                repository: this.value(
                  ...URLS.slice(0, 12),
                  this.wrong ? random.of(URLS) : URLS[0],
                ),
              }),
            }),
          ),
        }),
        ...(random.chance(50) && {
          tests: this.value(
            this.table({
              commit: this.value(COMMIT, this.wrong ? "main" : COMMIT),
              checksum: checksum(),
            }),
          ),
        }),
        ...(random.chance(30) && { keep_pins: this.value(true, false) }),
      });
    const entry = (settings) => () =>
      this.value(
        this.table({
          program: this.value("r/a.dl", "r/b.dl", "a.dl"),
          description: this.value("d", "é"),
          ...settings(),
        }),
      );
    const relations = () => this.value(this.list(["r", "s", "t"]));
    const rows = entry(() => ({
      relation: this.value("r", "s"),
      ...(random.chance(40) && { inputs: relations() }),
    }));
    const invariant = entry(() => ({
      relation: this.value("r"),
      severity: this.value("error", "warning"),
      message: this.value("m", "é"),
    }));
    const gate = entry(() => ({
      subjects: relations(),
      conditions: relations(),
      ...(random.chance(40) && { unavailable: relations(), inputs: relations() }),
    }));
    return this.table({
      format_version: this.version(),
      schema: this.value(".mara/schema.toml", "s"),
      documents: this.value(this.table({ format_version: this.version(), include: mixed(0) })),
      ...(random.chance(60) && {
        code: this.value(
          this.table({
            format_version: this.version(),
            languages: this.value(this.named(3, language)),
          }),
        ),
      }),
      ...(random.chance(80) && {
        rules: this.value(
          this.table({
            programs: random.chance(80) ? ["r/*.dl", "**/a.dl"] : mixed(0),
            ...(random.chance(50) && {
              time_limit_seconds: this.value(1, 10, 3600, { raw: "0o17" }, this.wrong ? 3601 : 5),
            }),
          }),
        ),
      }),
      queries: this.value(this.named(2, rows)),
      views: this.value(this.named(2, rows)),
      invariants: this.value(this.named(2, invariant)),
      gates: this.value(this.named(2, gate)),
    });
  }
  schema() {
    const { random } = this;
    const field = () =>
      this.value(
        this.table({
          ...random.of([
            { kind: "text" },
            { kind: "enum", values: this.list(PLAIN) },
            { kind: this.value("text", "enum"), values: this.value(this.list(NAMES)) },
          ]),
          ...(random.chance(30) && { required: this.value(true, false) }),
          ...(random.chance(30) && { repeatable: this.value(true, false) }),
        }),
      );
    const type = () =>
      this.value(
        this.table({
          id_prefix: this.value(
            "REQ-",
            "A-",
            "SUB-SYS2-",
            this.wrong ? random.of(["req-", "A", "-", "A--"]) : "B-",
          ),
          description: this.value("d", "é"),
          ...(random.chance(60) && { fields: this.value(this.named(3, field)) }),
        }),
      );
    const relation = () =>
      this.value(
        this.table({
          inverse: this.value(this.name(), "a_of", "b_of"),
          description: this.value("d"),
          targets: this.value(
            this.named(3, () => this.value(this.list(PLAIN.slice(0, this.wrong ? 6 : 4)))),
          ),
          ...(random.chance(30) && { same_type: this.value(true, false) }),
          ...(random.chance(30) && { acyclic: this.value(true, false) }),
        }),
      );
    return this.table({
      format_version: this.version(),
      statuses: this.value(this.list(PLAIN)),
      types: this.value(this.named(4, type)),
      relations: this.value(this.named(4, relation)),
    });
  }
}

const isTable = (value) => typeof value === "object" && !Array.isArray(value) && !("raw" in value);
const COMMENTS = ["# c", "# é𝄞", "#", '# "[a]"', "#\t= 1"];

/** Writes an object as TOML, in one of the many ways to write it. */
class Writer {
  constructor(random) {
    this.random = random;
  }
  key(name) {
    const { random } = this;
    if (/^[\w-]+$/.test(name) && !random.chance(8)) return name;
    if (!/['\n]/.test(name) && random.chance(40)) return `'${name}'`;
    return this.basic(name);
  }
  basic(text) {
    const escaped = (character) => {
      if (character === '"' || character === "\\") return `\\${character}`;
      if (character === "\n") return "\\n";
      if (!this.random.chance(3)) return character;
      return `\\U${character.codePointAt(0).toString(16).padStart(8, "0")}`;
    };
    return `"${Array.from(text, escaped).join("")}"`;
  }
  value(value) {
    const { random } = this;
    if (typeof value === "string") {
      if (random.chance(5) && !value.includes("'"))
        return `'''${random.chance(50) ? "\n" : ""}${value}'''`;
      if (random.chance(5)) return `"""\\\n  ${this.basic(value).slice(1, -1)}"""`;
      return random.chance(25) && !/['\n]/.test(value) ? `'${value}'` : this.basic(value);
    }
    if (Array.isArray(value)) {
      const between = random.chance(20)
        ? () => ` ${random.of(COMMENTS)}\n  `
        : () => random.of(["", " ", "\n"]);
      const items = value.map(
        (item, at) => this.value(item) + (at + 1 < value.length ? "," : random.of(["", "", ","])),
      );
      return `[${items.map((item) => between() + item).join("")}${between()}]`;
    }
    if (typeof value !== "object") return String(value);
    if ("raw" in value) return value.raw;
    const pairs = Object.entries(value).map(([key, item]) => {
      return `${this.key(key)}${random.of(["=", " = "])}${this.value(item)}`;
    });
    return `{${random.of(["", " "])}${pairs.join(random.of([",", ", ", ",\n"]))}${random.of(["", " "])}}`;
  }
  /** The lines of the settings of `table` whose keys start with `prefix`, and its tables of their own. */
  settings(table, prefix, header, groups) {
    const { random } = this;
    const lines = [];
    for (const [name, value] of Object.entries(table)) {
      const key = [...prefix, this.key(name)];
      const way = isTable(value)
        ? random.of(["header", "header", "header", "header", "inline", "dotted"])
        : "";
      if (way === "header") this.group(value, [...header, ...key], groups);
      else if (way === "dotted" && Object.keys(value).length)
        lines.push(...this.settings(value, key, header, groups));
      else {
        const comment = random.chance(12) ? ` ${random.of(COMMENTS)}` : "";
        lines.push(`${key.join(random.of([".", ".", " . "]))} = ${this.value(value)}${comment}`);
      }
    }
    return lines;
  }
  group(table, header, groups) {
    const { random } = this;
    const lines = this.settings(table, [], header, groups);
    // A header that only holds other tables can be left out.
    const needed = lines.length || !Object.keys(table).length || random.chance(50);
    if (needed) groups.push([`[${header.join(".")}]`, ...lines]);
  }
  document(table) {
    const { random } = this;
    const groups = [];
    const first = this.settings(table, [], [], groups);
    // Mostly as people write it, otherwise in any order.
    const rest = random.chance(50) ? groups.reverse() : random.shuffled(groups);
    if (rest.length && random.chance(4)) rest.push(random.of(rest));
    const text = [first, ...rest]
      .map((group) => [
        ...(random.chance(15) ? [random.of([...COMMENTS, "", " \t"])] : []),
        ...group,
      ])
      .flat()
      .map((line) => `${line}\n`)
      .join("");
    const ended = random.chance(5) ? text.trimEnd() : text;
    const mark = random.chance(4) ? BOM : "";
    return mark + (random.chance(20) ? crlf(ended) : ended);
  }
}

function written(random, count, kind) {
  return Array.from({ length: count }, () =>
    new Writer(random).document(new Model(random)[kind]()),
  );
}

const PIECES = [
  '"',
  "'",
  "\\",
  "\n",
  "\r\n",
  "\r",
  "[",
  "]",
  "{",
  "}",
  "=",
  ".",
  ",",
  "#",
  " ",
  "\t",
  "_",
  "-",
  "+",
]
  .concat([
    "0",
    "1",
    "e",
    "x",
    '"""',
    "'''",
    "\x00",
    "\x7f",
    "é",
    "\u2028",
    "😀",
    "[[",
    "]]",
    "\\u00e9",
    "\\q",
    BOM,
  ])
  .concat([
    "07:32",
    "1979-05-27 ",
    "a = 1\n",
    "[a]\n",
    "[[a]]\n",
    "\n[types.a]\n",
    "\n[code]\n",
    "a.b = 1\n",
  ])
  .map((piece) => Buffer.from(piece))
  .concat([Buffer.of(0xff), Buffer.of(0xe2, 0x82)]);

/** Small documents with one to three edits: bytes gone, added or changed, lines repeated or exchanged. */
function mutants(random, count, pool) {
  return Array.from({ length: count }, () => {
    let bytes = Buffer.from(random.of(pool));
    for (let edits = 1 + random.below(3); edits; edits -= 1) {
      const at = random.below(bytes.length + 1);
      const to = Math.min(bytes.length, at + random.of([0, 0, 1, 1, 2, 5, 20]));
      if (random.chance(60)) {
        const piece = random.chance(70) ? random.of(PIECES) : Buffer.alloc(0);
        bytes = Buffer.concat([bytes.subarray(0, at), piece, bytes.subarray(to)]);
      } else {
        const all = bytes.toString("latin1").split(/(?<=\n)/);
        const [one, other] = [random.below(all.length), random.below(all.length)];
        if (random.chance(50)) all.splice(one, 0, all[other]);
        else [all[one], all[other]] = [all[other], all[one]];
        bytes = Buffer.from(all.join(""), "latin1");
      }
    }
    return bytes;
  });
}

const TOKENS = [
  "a",
  "b",
  "a",
  '"a"',
  "'b'",
  '"\\u0061"',
  "1",
  "01",
  "'x'",
  '"\\q"',
  "=",
  "=",
  "=",
  ".",
  ",",
  "[",
  "]",
]
  .concat([
    "[[",
    "]]",
    "{",
    "}",
    "\n",
    "\n",
    "\r\n",
    "\r",
    " ",
    "#",
    "# c\n",
    '"""',
    "'''",
    "true",
    "1.5",
    "07:32",
  ])
  .concat(["\\", "é", "\ta = 1\n", "[a]\n", "[[a]]\n", "a.b = 1\n", "{a = 1}", "[1, 2]"]);

/** Tokens in any order, for the states of the grammar. */
const soup = (random, count) =>
  Array.from({ length: count }, () =>
    Array.from({ length: 2 + random.below(13) }, () => random.of(TOKENS)).join(""),
  );

/** Numbers, dates and times that are right or nearly so, one to a document. */
function scalars(random, count) {
  // Mostly the usual text of a part, otherwise one of the others.
  const part = (usual, ...others) => (random.chance(85) ? usual : random.of(others));
  const digits = () =>
    random.of([
      "0",
      "00",
      "01",
      "09",
      "12",
      "23",
      "24",
      "29",
      "30",
      "31",
      "59",
      "60",
      "61",
      "7",
      "123",
      "",
    ]);
  const two = (...usual) => part(random.of(usual), digits(), digits(), "1x", "é");
  const date = () =>
    `${part("2024", "1900", "2000", "2023", "0000", "99", "12345", "")}${part("-", "", ":")}${two("01", "02", "02", "04", "12")}${part("-", "", "--")}${two("01", "28", "29", "30", "31")}`;
  const decimals = () =>
    random.of(["", "", ".5", ".50", ".000", ".123456789", ".1234567891", ".1200000009", ".", ".x"]);
  const time = () =>
    `${two("00", "07", "23")}${part(":", "", ".")}${two("00", "59")}${part(`:${two("00", "59", "60")}${decimals()}`, "", "")}`;
  const offset = () =>
    part(
      random.of([
        "",
        "Z",
        "z",
        `${random.of(["+", "-"])}${two("00", "00", "07", "23")}${part(":", "")}${two("00", "00", "30", "59")}`,
      ]),
      "x",
      " ",
      "+",
      "-0:0",
    );
  const number = () =>
    `${part("", "+", "-")}${random.of(["", "", "", "0x", "0o", "0b", "0"])}${Array.from({ length: 1 + random.below(4) }, () => random.of(["0", "1", "7", "9", "f", "_", "42", "."])).join("")}${part("", "e1", "E+0_1", "e-", ".5", "_")}`;
  const value = () =>
    random.of([date, time, () => date() + part("T", "t", " ", "x") + time() + offset(), number])();
  return Array.from(
    { length: count },
    () => `a = ${value()}${random.of(["\n", "\n", "", " # é\n", " \r\n"])}`,
  );
}

/** A few patterns and paths of a few parts, so that most of them nearly match. */
function patterns(random, count) {
  const part = () => random.of(["a", "b", "ab", "é", "a.b", "", "aab", "𝄞", "é𝄞"]);
  const glob = () =>
    random.of([
      part,
      part,
      () => "**",
      () => "*",
      () => "?",
      () => `${part()}*${part()}`,
      () => `*${part()}*`,
      () => `?${part()}`,
      () => `**${part()}`,
      () => "*a*b",
    ])();
  const joined = (make) => Array.from({ length: 1 + random.below(4) }, make).join("/");
  return Array.from({ length: count }, () => {
    const given = Array.from({ length: 1 + random.below(3) }, () => joined(glob));
    const paths = Array.from({ length: 4 }, () => joined(part));
    return `${given.join("\n")}\n\n${paths.join("\n")}`;
  }).filter((record) => record.split("\n\n").length === 2 && !record.startsWith("\n"));
}

const URLS = [
  [
    "https://example.com/g",
    "HTTPS://Example.COM:443/g/",
    "https://example.com:8443//",
    "https://Example.org.:443/g",
  ],
  [
    "https://example.com/G/Rust/",
    "http://127.0.0.1:80/",
    "Http://127.0.0.1:0080/g",
    "http://[0:0:0:0:0:0:0:1]:9/x",
  ],
  [
    "http://127.1.2.3",
    "http://[::1]:9000/",
    "https://[2001:DB8::0:1]/",
    "https://[::ffff:1.2.3.4]:443",
  ],
  [
    "http://example.com/g",
    "http://localhost:8080",
    "http://128.0.0.1",
    "http://[::2]",
    "ftp://127.0.0.1/g",
    "",
  ],
  [
    "https://",
    "https://user:secret@example.com/g",
    "https://example.com/g?x=1",
    "https://example.com/a b",
  ],
  [
    "https://example.org:0/g",
    "https://example.org:65536/g",
    "https://example.org:443:443/g",
    "https://exa_mple.org/g",
  ],
  [
    "https://example..org/g",
    "https://[::1/g",
    "https://[example.org]/g",
    "https://example.org\\@other.org/g",
  ],
].flat();

/** URLs of a few parts, and addresses of both kinds in many spellings. */
function urls(random, count) {
  const group = () =>
    random.of(["0", "0", "0", "1", "ab", "00AB", "ffff", "FFFF", "12345", "g", ""]);
  const number = () => random.of(["0", "1", "127", "127", "255", "256", "01", "1000", ""]);
  const ipv4 = () => Array.from({ length: random.of([4, 4, 4, 4, 3, 5]) }, number).join(".");
  const groups = (most) => Array.from({ length: random.below(most + 1) }, group).join(":");
  const ipv6 = () =>
    random.of([
      // Right ones with several runs of zeros, of which the shortest form leaves out one.
      () => Array.from({ length: 8 }, () => random.of(["0", "0", "0000", "1", "A0"])).join(":"),
      () => Array.from({ length: random.of([8, 8, 7, 9]) }, group).join(":"),
      () => `${groups(4)}::${groups(4)}`,
      () => `${groups(3)}::${random.of(["", "ffff:", "FFFF:", "0:", "1:2:"])}${ipv4()}`,
      () => `${Array.from({ length: random.of([6, 6, 5, 7]) }, group).join(":")}:${ipv4()}`,
    ])();
  const host = () =>
    random.of([
      ipv4,
      () => `[${ipv6()}]`,
      () => `[${ipv6()}]`,
      () => random.of(["Example.org", "a.", "a..b", "é.org", "a_b", "localhost", "", "-", "."]),
    ])();
  const port = () =>
    random.of([
      "",
      "",
      "",
      ":",
      ":80",
      ":443",
      ":0443",
      ":0",
      ":65535",
      ":65536",
      ":99999",
      ":000443",
      ":8o",
      "x",
    ]);
  const rest = () =>
    random.of([
      "",
      "/",
      "//",
      "/g/",
      "/a//b/",
      "/é",
      "?q",
      "/#",
      "/\u00a0",
      "/\u0085",
      "/\x01",
      "\\",
      "/@",
      "@h",
      "/]:",
    ]);
  const scheme = () =>
    random.of(["https://", "http://", "http://", "HTTP://", "hTTps://", "https:/", "é://"]);
  const right = () => `https://[${ipv6()}]${random.of(["", ":443", ":80"])}/g`;
  const any = () => scheme() + host() + port() + rest();
  return [...URLS, ...Array.from({ length: count }, () => (random.chance(30) ? right() : any()))];
}

/**
 * The records of each group: `{ name, kind, records }`. `count` is how many random ones there are in all,
 * and the fixed ones come on top.
 */
export function groups(seed, count) {
  const share = (percent) => Math.ceil((count * percent) / 100);
  const random = (stream) => new Random(seed, stream);
  const fixed = [...files(), ...forms()];
  const configurations = written(random(1), share(22), "configuration");
  const schemas = written(random(2), share(22), "schema");
  const small = [...fixed, ...configurations, ...schemas].filter((text) => text.length < 3000);
  // The same documents again, after others: an answer depends on nothing that came before it.
  const again = random(3).shuffled(small).slice(0, 500);
  return [
    { name: "files", kind: "d", records: files() },
    { name: "forms", kind: "d", records: forms() },
    { name: "states", kind: "d", records: states(random(4), share(10)) },
    { name: "sizes", kind: "d", records: sizes() },
    { name: "configurations", kind: "d", records: configurations },
    { name: "schemas", kind: "d", records: schemas },
    { name: "mutants", kind: "d", records: [...mutants(random(5), share(22), small), ...again] },
    { name: "tokens", kind: "d", records: soup(random(6), share(6)) },
    { name: "scalars", kind: "d", records: scalars(random(9), share(8)) },
    { name: "patterns", kind: "p", records: patterns(random(7), share(5)) },
    { name: "repositories", kind: "r", records: urls(random(8), share(5)) },
  ];
}
