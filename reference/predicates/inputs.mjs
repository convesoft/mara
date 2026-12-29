// The generated expressions and texts of reference/predicates.mjs. They hold no expected answer:
// oracle.rs asks the regex crate.

import { pairsOf, tablesOf, valuesOf } from "../../scripts/break-tables.mjs";

/** A generator of numbers, always the same for one seed (Mulberry32). */
export function random(seed) {
  let state = seed;
  const below = (limit) => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) % limit;
  };
  const pick = (from) => from[below(from.length)];
  return { below, pick, chance: (percent) => below(100) < percent };
}

const range = (from, to) => Array.from({ length: Math.max(0, to - from) }, (_, i) => from + i);
const unique = (values) => [...new Set(values)];
const text = (...scalars) => String.fromCodePoint(...scalars);
const nest = (open, inner, close, depth) => open.repeat(depth) + inner + close.repeat(depth);

const FILES = {
  Grapheme_Cluster_Break: "grapheme_cluster_break.rs",
  Sentence_Break: "sentence_break.rs",
  Word_Break: "word_break.rs",
  General_Category: "general_category.rs",
  Script: "script.rs",
  Script_Extensions: "script_extension.rs",
  Age: "age.rs",
};
const BREAKS = ["Grapheme_Cluster_Break", "Sentence_Break", "Word_Break"];
const SHORT = { Grapheme_Cluster_Break: "gcb", Sentence_Break: "sb", Word_Break: "wb" };

/** What the crate knows of each property with values: its spellings, values and their sets. */
function properties({ read }) {
  const values = { "property_values.rs": read("property_values.rs") };
  const names = pairsOf(read("property_names.rs"));
  const known = Object.entries(FILES).map(([property, file]) => {
    const spellings = names.filter(([, to]) => to === property).map(([from]) => from);
    return [property, { spellings, names: valuesOf(values, property), sets: tablesOf(read(file)) }];
  });
  return { names, known: Object.fromEntries(known) };
}

/** `name` with other letters, signs and an `is`, which the crate mostly reads past. */
function loosened(name, { below, pick, chance }) {
  let written = Array.from(name, (c) => (chance(50) ? c.toUpperCase() : c)).join("");
  for (let i = below(3); i > 0; i -= 1) {
    const at = below(written.length + 1);
    written = written.slice(0, at) + pick([..." _-é\u00a0"]) + written.slice(at);
  }
  return pick(["", "", "is", "Is", "iS", "IS", "is_", "isis"]) + written;
}

/** Every property and value of the crate under each of its names, and each set on every scalar. */
export function everyProperty(crate, seed) {
  const chosen = random(seed);
  const { names, known } = properties(crate);
  const expressions = names.flatMap(([name, property]) => [
    String.raw`\p{${name}}`,
    String.raw`\p{${property}}`,
    String.raw`\p{${name}=yes}`,
    String.raw`\p{${name}=Lu}`,
    String.raw`\p{${name}=Greek}`,
  ]);
  const scalars = tablesOf(crate.read("property_bool.rs")).map(([name]) => String.raw`\p{${name}}`);
  const special = { General_Category: ["Any", "Assigned", "ASCII"] };
  for (const [property, { spellings, names: values, sets }] of Object.entries(known)) {
    for (const value of unique(values.flat())) {
      expressions.push(String.raw`\p{${value}}`);
      for (const name of [property, ...spellings])
        expressions.push(String.raw`\p{${name}=${value}}`);
    }
    // The name of an age is not that of its constant.
    const named = new Map(values.map(([from, to]) => [to, from]));
    const listed = [...sets.map(([value]) => value), ...(special[property] ?? [])];
    for (const value of listed)
      scalars.push(String.raw`\p{${property}=${named.get(value) ?? value}}`);
  }
  scalars.push(String.raw`\w`, String.raw`\d`, String.raw`\s`);
  // Loose names, also of values that another property has.
  const alone = names.map(([name]) => name);
  const all = Object.values(known);
  for (let i = 0; i < 3000; i += 1) {
    const { spellings, names: values } = chosen.pick(all);
    const value = chosen.pick(chosen.chance(90) ? values : chosen.pick(all).names)[0];
    const sign = chosen.pick(["=", ":", "!=", "=", "=="]);
    const pair = loosened(chosen.pick(spellings), chosen) + sign + loosened(value, chosen);
    const one = loosened(chosen.pick([chosen.pick(alone), value]), chosen);
    expressions.push(`\\${chosen.pick("pP")}{${chosen.chance(70) ? pair : one}}`);
  }
  for (const each of ["isc", "Is_C", "is-c", "isisc", "gc=isc", "gc=is c", "L&", "gc=L&", "^Greek"])
    expressions.push(String.raw`\p{${each}}`);
  // Folding a set is what is likely to differ, more than turning it around.
  const folded = scalars.flatMap((written) => [written, `(?i)${written}`]);
  return { expressions: unique(expressions), scalars: unique(folded) };
}

/** Expressions with the break properties: names, signs, comments, classes, flags and repeats. */
export function breaks(crate, seed) {
  const { below, pick, chance } = random(seed);
  const { known } = properties(crate);
  const out = [];
  const spelled = (property) => pick(known[property].names)[0];
  // Every value of the other two properties, which most often is refused.
  for (const property of BREAKS)
    for (const other of BREAKS.filter((each) => each !== property))
      for (const [value] of known[other].names)
        out.push(String.raw`\p{${SHORT[property]}=${value}}`);
  const loose = (name) => loosened(name, { below, pick, chance });
  for (let i = 0; i < 500; i += 1) {
    const property = pick(BREAKS);
    const [name, value] = [loose(pick(known[property].spellings)), loose(spelled(property))];
    out.push(`\\${pick("pP")}{${name}${pick(["=", ":", "!=", "=", "=="])}${value}}`);
  }
  const inside =
    "wb,Word_Break,gcb,sb,wb=,=CR,wb:,wb!=,:,=,!=,,wb=CR=,wb=C=R,wb:CR=x,wb=CR:x,wb!CR,wb=!CR," +
    "wb!:CR,wb:=CR,wb=CR!=x,wb!=CR=,^wb=CR,wb=^CR,wb=C&R,wb=CR&,lb=CR,Line_Break=CR,InCB=Extend," +
    "ALetter,SpacingMark,wb=\\x41,wb={CR},wb=[CR], wb = CR ,is=CR,wb=is,wb=isc,gcb=isc,sb=isc";
  out.push(...inside.split(",").map((each) => String.raw`\p{${each}}`));
  out.push(
    String.raw`\P{^wb=CR}`,
    String.raw`\p{wb=CR`,
    String.raw`\p{wb`,
    String.raw`\p`,
    String.raw`\p {wb=CR}`,
    String.raw`\\p{wb=CR}`,
    String.raw`\\\p{wb=CR}`,
    String.raw`\Q\p{wb=CR}\E`,
    String.raw`[[:alpha:]\p{wb=CR}]`,
    String.raw`[[:nope:]\p{wb=CR}]`,
  );
  // With `x`, blanks and comments between the parts, and a `#` that hides a brace, a sign or an end.
  const gaps = [" ", "\n", "\t", "#\n", "# a\n", "# }\n", "# ]\n", "#]\n", "##\n", "# & ^\n"];
  gaps.push("\u00a0", "\u2028", "\v", "\x85", "# é\n ", " # - \n");
  const gap = (part) => (chance(30) ? part + pick(gaps) : part);
  for (let i = 0; i < 400; i += 1) {
    const property = pick(BREAKS);
    const parts = [`\\${pick("pP")}`, "{", SHORT[property], pick(["=", ":", "!="])];
    let written = [...parts, spelled(property), "}"].map(gap).join("");
    if (chance(50)) {
      const tail = [pick(["-", "--", "-a", "a-", "&&", "~~", ""])];
      tail.push(pick(["]", "a]", String.raw`\p{wb=LF}]`, String.raw`\n]`, "[ab]]"]));
      const middle = tail.map((part) => pick(["", "", ...gaps]) + part).join("");
      written = `[${pick(["", "^", "a", "a-", "-", "]"])}${written}${middle}`;
    } else written += pick(["", "+", "{2}", "a", "*b"]);
    const start = pick(["(?x)", "(?x)", "(?x:", "", "(?-x)", "(?x)(?-x:"]);
    out.push(start + written + (start.endsWith(":") ? "\n)" : ""));
  }
  const one = () => {
    const property = pick(BREAKS);
    const [name, sign] = [pick([SHORT[property], property]), pick(["=", "=", ":", "!="])];
    const value = chance(95) ? pick(known[property].sets)[0] : spelled(property);
    return `\\${pick("ppP")}{${name}${sign}${value}}`;
  };
  const items = [one, one, one, () => pick([..."akKsSſßσ0. "]), () => "a-z", () => "[:alpha:]"];
  items.push(
    () => String.raw`\w`,
    () => String.raw`\p{L}`,
    () => String.raw`\x{300}-\x{36f}`,
    () => `a-${one()}`,
    () => `${one()}-`,
    () => `${one()}-z`,
    () => String.raw`\-`,
    () => pick(["é", "가-힣"]),
    (depth) => (depth < 4 ? set(depth + 1) : "x"),
  );
  const set = (depth = 0) => {
    const parts = range(0, pick([1, 1, 2, 3])).map(() => {
      return range(0, 1 + below(3))
        .map(() => pick(items)(depth))
        .join("");
    });
    return `[${pick(["", "", "^", "-", "]", "^-"])}${parts.join(pick(["&&", "--", "~~"]))}]`;
  };
  const flags = "i,x,-u,u,i-u,-i,-x,ix,iu,s,U,m-i,u-x,-xu,i-x".split(",");
  const tree = (depth = 0) => {
    const kind = below(100);
    const next = () => tree(depth + 1);
    if (depth > 3 || kind < 30) return one();
    if (kind < 60) return set();
    if (kind < 68) return next() + pick(["*", "+", "?", "{2}", "{1,3}", "+?"]);
    if (kind < 78) return `(?${pick(flags)}:${next()})`;
    if (kind < 85) {
      const flag = chance(50) ? `(?${pick(flags)})` : "";
      return `(${pick(["", "?:", `?P<n${below(1e6)}>`])}${flag}${next()})${next()}`;
    }
    return next() + (kind < 92 ? "" : "|") + next();
  };
  for (let i = 0; i < 1600; i += 1) {
    const start = pick(["", "", "(?i)", "(?u)", "(?-u)", "(?x)"]) + pick(["", "^"]);
    out.push(start + tree() + pick(["", "$"]));
  }
  // Blanks and comments that end early or late, without these properties.
  out.push(
    "(?x)(\u2028?:a)b",
    "(?x)(\u00a0?!a)b",
    "(?x)(\u00a0# )\n?i:a)b",
    "(?x)[\u00a0]a]",
    "(?x)[\u00a0^a]",
    "(?x)\\p\u00a0{L}",
    "(?x)\\p{L\u2028u}",
    "(?x)\\p{L# & }\n}",
    "\\p\u00a0{L}",
    "(?x)[a- # - \n\\p{L}]",
    "(?x)[^\\p{L}}-# a\n]",
    "(?x)[a-# }\n]",
    "(?x)[}-# a\n]",
  );
  return { expressions: unique(out), texts: breakTexts(known, random(seed + 1)) };
}

/** The ends of some ranges of each set, with their neighbors, alone and in pairs. */
function breakTexts(known, { below, pick }) {
  const near = new Set([...range(0, 128), 0x17f, 0x212a, 0xdf, 0x1e9e, 0x3c2, 0x3c3, 0x345]);
  for (const property of BREAKS)
    for (const [, ranges] of known[property].sets) {
      const ends = ranges.flat();
      const some = [...ends.slice(0, 2), ...ends.slice(-2), ...range(0, 4).map(() => pick(ends))];
      for (const end of some) for (const each of [end - 1, end, end + 1]) near.add(each);
    }
  const scalar = (c) => c >= 0 && c < 0x110000 && (c < 0xd800 || c > 0xdfff);
  const scalars = [...near].filter(scalar).sort((a, b) => a - b);
  const bytes = [[], [0xff], [97, 0xff, 98], [0xe9], [0xed, 0xa0, 0x80]].map((b) => Buffer.from(b));
  const pairs = range(0, 300).map(() => {
    return text(pick(scalars), pick(scalars)) + ["", "a", "\r\n", "\u0301"][below(4)];
  });
  return [
    ...bytes,
    ...unique([...scalars.map((c) => text(c)), ...pairs]).map((t) => Buffer.from(t)),
  ];
}

/** Expressions at and past the limits of the crate and of Blood's own regex package. */
export function limits(seed) {
  const { pick } = random(seed);
  const out = [];
  // That package stops at 31 groups and 32 classes, and the crate at 250 levels.
  const nested = [
    ["(?:", "a", ")"],
    ["(", "a", ")"],
    ["(?:", "ab|c", ")"],
    ["(?:x", "a", ")?"],
    ["(?:x|", "a", ")"],
    ["(?:", "a", ")*"],
    ["(?i:", "k", ")"],
    ["[", "a", "]"],
    ["[^", "a", "]"],
    ["[b", "a", "]"],
    ["[^b", "a", "]"],
    ["[", "a&&[ab]", "]"],
    ["[a-z--[", "m", "]]"],
    ["[a-z~~[", "m", "]]"],
    ["[\\w&&", "[^b]", "]"],
    ["[", "\\p{wb=ALetter}", "]"],
    ["[^", "\\P{gcb=LV}", "]"],
    ["[", "[:alpha:]", "]"],
    ["[", "[:nope:]", "]"],
  ];
  for (const n of [30, 31, 32, 33, 100, 124, 125, 126, 248, 249, 250, 251, 252]) {
    for (const [open, inner, close] of nested) {
      const written = nest(open, inner, close, n);
      out.push(written, `^${written}$`);
    }
    out.push(
      `(?x)${nest("[ # ]\n ^ ", "a-c", " ]", n)}`,
      `(?i)${nest("[^", "k", "]", n)}`,
      `(?-u)${nest("[^", "a", "]", n)}`,
      nest("(?x: # )\n", "a", "\n)", n),
      nest("(?:", nest("[", "a", "]", n >> 1), ")", n >> 1),
    );
    const ends = ["", "?", "+", "*", "{1,2}"].slice(0, n < 34 ? 5 : 2);
    for (let i = 0; i < 3; i += 1) {
      const opens = range(0, n).map(() => pick(["(?:", "(", "(?i:", "(?:b?"]));
      out.push(`${opens.join("")}a${opens.map(() => `)${pick(ends)}`).join("")}`);
    }
  }
  // Properties in a row stop at the size of the program.
  const rows = [
    ["\\p{wb=ALetter}", range(284, 294)],
    ["\\p{sb=OLetter}", range(286, 304)],
    ["\\p{sb=Lower}", range(368, 382)],
    ["\\P{wb=ALetter}", range(10, 21).map((n) => n * 20)],
    ["[\\p{wb=ALetter}a]", range(24, 30).map((n) => n * 10)],
    ["\\p{gcb=LV}", range(1, 8).map((n) => n * 300)],
  ];
  for (const [written, near] of rows)
    for (const n of [1, 31, 32, 249, 250, 251, 260, 270, 280, ...near])
      out.push(written.repeat(n), `^${written.repeat(n)}$`);
  for (const n of [100, ...range(140, 151)])
    out.push(`^${"\\p{wb=ALetter}\\p{sb=OLetter}".repeat(n)}$`);
  // Captures and different characters: 16,384 of each in Blood's package. The crate accepts 40,000
  // captures too, but its first search asks for 76.8 GB.
  const apart = (n, step) =>
    range(0, n).map((i) => text(step * i < 20_000 ? 0x4e00 + step * i : 0x10000 + step * i));
  for (const n of [16383, 16384, 16385]) out.push(`^${"(a)".repeat(n)}$`, `^${"()".repeat(n)}a$`);
  for (const n of [16383, 16384, 16385, 40000])
    out.push(`^${apart(n, 1).join("")}$`, `^[${apart(n, 2).join("")}]$`);
  const branches = range(0, 17_000);
  out.push(
    `^(?:${branches.map((i) => `(?P<n${i}>a${i})`).join("|")})$`,
    `^(?:${branches.map((i) => `[${text(0x3400 + 2 * i, 0x10000 + 2 * i)}]b`).join("|")})$`,
  );
  // Length: 1,048,576 bytes in Blood's package, and no limit in the crate.
  for (const n of [2 ** 20 - 1, 2 ** 20, 2 ** 20 + 1, 3 * 2 ** 20]) {
    const words = range(0, 4000).map((i) => {
      return String(i).padStart(5, "0") + "abcdefghij".repeat(Math.floor(n / 40_000));
    });
    out.push(
      `(?x)^a$#${"c".repeat(n - 8)}`,
      `(?x)^a${" ".repeat(n - 7)}$`,
      `^[${"ab".repeat(n).slice(0, n - 4)}]$`,
      `^[${"\\w".repeat((n - 4) >> 1)}]$`,
      `^${"(?i)".repeat((n - 3) >> 2)}a$`,
      `^a{${"0".repeat(n - 6)}1}$`,
      `^(?:${"|".repeat(n - 7)}a)$`,
      `(?x)[a- #${"c".repeat(n - 14)}\nz]`,
      words.join("|"),
      `^(?:${words.join("|")})$`,
      `^(?:${"a".repeat(n - 6)})$`,
    );
  }
  const names = [
    "",
    "a",
    "_",
    "1a",
    "a1",
    "a.b",
    "a[0]",
    ".a",
    "é",
    "¾",
    "a¾",
    "名字",
    "a-b",
    "a b",
  ];
  out.push(...[...names, "a☃"].map((name) => `(?P<${name}>a)`));
  out.push(
    "(?<a>a)(?<a>b)",
    "(?<a>a)(?P<b>b)",
    "(?P<a",
    "(?<a",
    "(?P<",
    "(?P",
    "(?<",
    "(?P>a)",
    "(?P=a)",
    "(?x)( ?P<a>a)",
    "(?x)(?P< a>a)",
    "(?x)(?P <a>a)",
  );
  // Parts that match nothing, not even the empty text, alone and repeated.
  const never = "[^\\s\\S]";
  const nothing = ["", "*", "?", "+", "{2}", "{0,2}"].map((end) => never + end);
  nothing.push(
    `(?:${never}{2})*`,
    `(?:${never}|b)*`,
    `(?:${never}|${never}a)*`,
    `(${never}*)+`,
    `(?:a${never})?`,
    `(?:a|${never}){2}`,
  );
  for (const e of nothing) out.push(`^${e}$`, `^a${e}$`, `^${e}a`, `(?:${e}|x)a`);
  // Assertions beside bytes that are no character.
  const looks = "\\b \\B \\< \\> \\b{start} \\b{end} \\b{start-half} \\b{end-half} ^ $ \\A \\z";
  for (const look of looks.split(" "))
    for (const f of ["", "(?-u)", "(?m)", "(?mR)", "(?R)"])
      out.push(
        f + look,
        `${f}${look}a`,
        `${f}a${look}`,
        `${f}${look}\\n`,
        `${f}\\r${look}`,
        `^${f}(?s-u:.)${look}(?s-u:.)$`,
        `${f}(?:${look})*é${look}`,
        `${f}(?:${look}|b){3}a`,
      );
  return { expressions: unique(out), texts: limitTexts(apart) };
}

function limitTexts(apart) {
  const bytes = [
    [],
    ...range(0, 256).map((c) => [c]),
    [0xff, 97],
    [97, 0xff],
    [0xc3, 97],
    [97, 0xc3],
    [0xa9, 97],
    [97, 0xa9],
    [0xed, 0xa0, 0x80],
    [0xf4, 0x90, 0x80, 0x80],
    [0xc0, 0x80],
    [0xe9, 0x80],
  ];
  const texts = [...Array.from("é가힣ſKſ名\u2028😀\u4e00\u4e02"), "ab", "ba", "xa", "xxa", "bbba"];
  texts.push(
    "a\n",
    "\na",
    "\r\n",
    "\n\r",
    "a\r\nb",
    "\r\r",
    "\n\n",
    "éa",
    "aé",
    "a16999",
    "a17000",
    "㐀b",
    "㐁b",
  );
  const lengths = [30, 31, 32, 33, 100, 249, 250, 251, 260, 270, 280, ...range(284, 293), 300];
  lengths.push(...range(372, 378), 380, 400, 16383, 16384, 16385, 40000);
  texts.push(...lengths.map((n) => "a".repeat(n)));
  texts.push(...range(1, 8).map((n) => "가".repeat(n * 300)));
  texts.push(...[31, 32, 249, 250, 251].map((n) => `${"x".repeat(n)}a`));
  texts.push(...[16383, 16384, 16385].map((n) => apart(n, 1).join("")));
  for (const start of ["00000", "03999", "04000"])
    texts.push(...[1, 26, 27, 78].map((n) => start + "abcdefghij".repeat(n)));
  return [...bytes.map((b) => Buffer.from(b)), ...unique(texts).map((t) => Buffer.from(t))];
}

/** Each flag alone, turned on and off. `x` also changes what a blank or a `#` in a class is. */
const FLAGS = [..."imsUuRx"].flatMap((flag) => [flag, `-${flag}`]);
/** Parts that one flag or another reads in another way, or that none does. */
const PARTS = [
  "[a ]",
  "[^a ]",
  "[ a]",
  "[a #\n]",
  "[a#b\n]",
  "[a- # b\nk]",
  "[a [k ]]",
  "[a k&&[k ]]",
  "[a k--[k ]]",
  "[a k~~[k ]]",
  "[k]",
  "[^k]",
  "[a-k]",
  "[ks]",
  "[[:lower:] ]",
  "[[:^lower:] ]",
  "[\\w ]",
  "[^\\w ]",
  "[\\x{212a} ]",
  "[é]",
  "[\\n]",
  "[^\\n]",
  "[\\r\\n ]",
  "\\w",
  "\\W",
  "\\s",
  "\\d",
  "\\p{Lu}",
  "\\P{Lu}",
  "\\p{L l}",
  "\\pL",
  "\\p L",
  ".",
  "k",
  "K",
  " ",
  "#",
  "a b",
  "a#b\n",
  "é",
  "\\x{e9}",
  "\\xe9",
  "\\ ",
  "^",
  "$",
  "\\b",
  "\\B",
  "a{1, 2}",
  "a+?",
  "(a )",
  "(?:a |k)",
];

/**
 * Expressions that hold the same part more than once, each time under other flags, so that nothing
 * learned from one can stand for another.
 */
export function flags(seed) {
  const { below, pick, chance } = random(seed);
  const out = [];
  for (const part of PARTS)
    for (const flag of FLAGS)
      out.push(
        `^${part}(?${flag}:${part})$`,
        `^(?${flag}:${part})${part}$`,
        `^(?:(?${flag})${part})${part}$`,
        `^${part}(?${flag})${part}$`,
        `(?${flag}:${part})|${part}${part}`,
      );
  // Any flags together, some of them turned off again.
  const some = () => {
    const chosen = [..."imsUuRx"].filter(() => chance(35));
    const off = chosen.filter(() => chance(40));
    const on = chosen.filter((flag) => !off.includes(flag)).join("");
    return chosen.length ? on + (off.length ? `-${off.join("")}` : "") : pick(FLAGS);
  };
  // Few different parts in one expression, so that they repeat.
  const tree = (parts, depth) => {
    const next = () => tree(parts, depth + 1);
    const kind = below(100);
    if (depth > 4 || kind < 30) return pick(parts);
    if (kind < 55) return `(?${some()}:${next()}${next()})`;
    if (kind < 65) return `(?:(?${some()})${next()})${next()}`;
    if (kind < 73) return `(?${some()})${next()}`;
    if (kind < 80) return `(?:${next()})${pick(["*", "+", "?", "{2}", "??", "{0,2}?"])}`;
    if (kind < 87) return `(?:${next()}|${next()})`;
    return next() + next();
  };
  for (let i = 0; i < 4000; i += 1) {
    const parts = range(0, 1 + below(2)).map(() => pick(PARTS));
    const start = pick(["^", "^", "", `(?${some()})`, `(?${some()})^`]);
    out.push(start + tree(parts, 0) + tree(parts, 1) + pick(["$", "$", ""]));
  }
  const letters = [..."akKbs #\n\ré1", "\u212a", "\u017f"].map((each) => Buffer.from(each));
  letters.push(Buffer.of(0xe9), Buffer.of(0x80));
  const texts = [Buffer.alloc(0), ...letters];
  for (const first of letters)
    for (const second of letters) texts.push(Buffer.concat([first, second]));
  for (let i = 0; i < 400; i += 1)
    texts.push(Buffer.concat(range(0, 3 + below(4)).map(() => pick(letters))));
  return { expressions: unique(out), texts: uniqueBytes(texts) };
}

const uniqueBytes = (texts) => [...new Map(texts.map((t) => [t.toString("latin1"), t])).values()];

/** What can stand beside a boundary: characters of every length, in \w and not, and broken ones. */
const PIECES = [
  // Of one to four bytes, a letter and another.
  "61 23 c3a9 c2a1 eab080 e29883 f09d929c f09f9880",
  // Cut after each byte.
  "c3 ea eab0 f0 f09d f09d92",
  // Bytes that continue nothing, up to more than one character has.
  "80 a9 8080 808080 80808080 8080808080",
  // A character or a cut one, and bytes that continue it no more.
  "6180 2380 618080 23808080 2380808080 c3a980 c2a18080 eab08080 e2988380 f09d929c80 eab061 f09d9261",
  // Too long, a surrogate, past the last character, and bytes that no character has.
  "c080 c1a1 e08080 e081a1 f0808080 eda080 f4908080 f5808080 f8 ff 0a 0d 0d0a",
]
  .join(" ")
  .split(" ")
  .map((hex) => Buffer.from(hex, "hex"));

const LOOKS = "\\b \\B \\< \\> \\b{start} \\b{end} \\b{start-half} \\b{end-half} ^ $ \\A \\z".split(
  " ",
);

/** Every kind of boundary at every place in and between valid, cut and invalid characters. */
export function boundaries(seed) {
  const { below, pick, chance } = random(seed);
  const looks = LOOKS.flatMap((look) =>
    ["", "-u", "m", "mR", "mR-u"].map((f) => `(?${f}:${look})`),
  );
  const out = [];
  for (const look of looks) {
    out.push(look);
    // Anchored, so that one place alone decides.
    for (const n of range(0, 9)) out.push(`^(?s-u:.{${n}})${look}`);
    for (const n of range(0, 9)) out.push(`${look}(?s-u:.{${n}})$`);
    // Beside bytes that the crate looks for first.
    for (const byte of ["\\x80", "\\xa9", "\\xc3", "\\xea", "\\xff", "a", "#"])
      out.push(`(?-u:${byte})${look}`, `${look}(?-u:${byte})`, `(?-u:${byte})${look}(?-u:[^a])`);
    for (const other of ["é", "가", ".", "\\w", "\\W", "[^a]"])
      out.push(other + look, look + other, `(?s-u:.)${look}${other}`, `${other}${look}(?s-u:.)`);
  }
  // How a boundary is written, also in a class and where a brace begins a count or nothing.
  const names = "start,end,start-half,end-half,START,start-,-start,half,start_half,st art, start ,";
  const braces = [...names.split(","), "1", "0,1", " 1 ", ",2", "a1", "é", "start\n", "# \nstart"];
  for (const inner of braces)
    for (const start of ["", "(?x)", "(?-u)"])
      for (const [open, close] of [
        ["", ""],
        ["", "+"],
        ["a", "a"],
        ["[", "]"],
        ["(?:", "){2}"],
      ])
        out.push(`${start}${open}\\b{${inner}}${close}`, `${start}${open}\\b{${inner}${close}`);
  out.push("\\b {start}", "(?x)\\b {start}", "\\B{start}", "\\<{end}", "[\\b]", "[\\B]", "[a-\\b]");
  const step = () => {
    if (chance(45)) return pick(looks);
    const part = pick(["(?s-u:.)", "(?-u:\\x80)", "(?-u:[\\x80-\\xff])", "\\w", "\\W", "a", "é"]);
    return part + pick(["", "", "*", "+", "?", "{2}"]);
  };
  for (let i = 0; i < 1500; i += 1) {
    const steps = () =>
      range(0, 1 + below(4))
        .map(step)
        .join("");
    const one = chance(25) ? `(?:${steps()}|${steps()})${steps()}` : steps();
    out.push(pick(["", "^"]) + one + pick(["", "$"]));
  }
  const texts = [Buffer.alloc(0), ...PIECES];
  for (const left of PIECES) for (const right of PIECES) texts.push(Buffer.concat([left, right]));
  for (let i = 0; i < 600; i += 1)
    texts.push(Buffer.concat(range(0, 3 + below(2)).map(() => pick(PIECES))));
  return { expressions: unique(out), texts: uniqueBytes(texts) };
}

/** Expressions whose size or nesting is near what the crate allows, or which have no size. */
export function sizes() {
  const out = [];
  // The text inside adds no level or, as a class, one.
  for (const n of [250, 251]) {
    for (const [open, close] of [
      ["(?:", ")"],
      ["(", ")"],
      ["", "*"],
      ["", "{1}"],
      ["[", "]"],
    ])
      out.push(nest(open, "a", close, n));
    for (const inner of ["[ab]", "ab", "a|b", "(?i)a", "(?i)"])
      out.push(nest("(?:", inner, ")", n - 1));
    out.push(nest("[", "ab", "]", n - 1), nest("[", "a&&b", "]", n - 1));
    out.push(nest("[", "a&&bc", "]", n - 2));
  }
  // The crate looks for literals of up to 100 bytes, so a longer one has a size. The branch that
  // never matches adds no literal, so the crate builds nothing for it unless an anchor, a capture
  // or another match is there.
  const long = "test_case_".repeat(33_000);
  out.push(long, `^${long}`, `(${long})`, `${long}[ab]`, `${long}[a-z]`, `${long}?`);
  const never = "a|[^\\s\\S]{200000}";
  out.push(never, `^(?:${never})`, `(${never})`, `(?:${never})[a-z]`);
  // Every match of a later branch begins with an earlier one, which is all that the crate looks for.
  for (const behind of ["a|ab[bc]{400000}", "ab|ac|a[bc]x{400000}", "é|éa?[xy]{400000}"])
    out.push(behind, `^(?:${behind})`, `(?:${behind})b`, `x?(?:${behind})`);
  const words = range(0, 3000).map((i) => {
    return `test_${String(i).padStart(5, "0")}_${"abcdefghij".repeat(11)}`;
  });
  for (const n of [2999, 3000]) {
    const some = words.slice(0, n);
    out.push(some.join("|"), `^(?:${some.join("|")})$`, `(?i:x)|${some.slice(1).join("|")}`);
  }
  for (const n of [30, 31, 32, 33]) out.push(nest("(?:", "a", ")", n), nest("[", "a", "]", n));
  for (const n of [16383, 16384, 16385]) out.push("(a)".repeat(n));
  for (const n of [2 ** 20, 2 ** 20 + 1]) {
    const branches = range(0, 3000)
      .map((i) => String(i).padStart(4, "0") + "abcdefghij".repeat(34))
      .join("|");
    out.push(branches + "x".repeat(n - branches.length));
  }
  return unique(out);
}
