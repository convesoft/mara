// Markdown for reference/markdown.mjs, always the same for one seed. What a parser reads in a line depends
// on the lines around it, so these documents put equal pieces into different surroundings: inside, after
// and before other blocks, with and without the marks that carry a container on, and cut at any place.

/** A generator of numbers below a limit, by Tommy Ettinger's mulberry32. */
function random(seed) {
  let state = seed | 0;
  return (limit) => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) % limit;
  };
}

/** Bytes of one kind of markup, of which any short sequence is a case of its own. */
const ALPHABETS = [
  ["*", "*", "_", "_", "**", "~", "~~", "a", "é", " ", ".", "\n", "\\"],
  ["[", "[", "]", "]", "(", ")", "!", "a", "b", "\\", " ", "\n", "<", ">", '"', "'", "[a]: /u\n"],
  ["`", "`", "``", "```", "a", "b", "c", "\\", " ", "\n", "|", "é", "*", "[", "]"],
  [
    "<",
    ">",
    "/",
    "a",
    "=",
    '"',
    "'",
    " ",
    "\n",
    "!",
    "-",
    "--",
    "?",
    "<![CDATA[",
    "<![CDATA[",
    "]]",
    "]>",
    "\\",
    ":",
    "@",
  ],
  ["|", "|", "|", "-", "-", ":", " ", "\n", "\n", "a", "\\", "\\|", "`", "*", "|-|\n", "> ", "- "],
  [
    ">",
    "> ",
    "-",
    "- ",
    "+ ",
    "1. ",
    "2) ",
    " ",
    "  ",
    "    ",
    "\t",
    "\n",
    "\n",
    "a",
    "#",
    "```",
    "=",
    "* * *",
  ],
  [
    "[^a]",
    "[^a]: ",
    "[^b]",
    "[^b]: ",
    "[a]",
    "[a]: ",
    "/u",
    " ",
    "    ",
    "\n",
    "\n\n",
    "x",
    '"t"',
    "- ",
    "> ",
    "|",
    "|-|",
  ],
  [
    "&",
    "amp;",
    "#",
    "x",
    "41;",
    "0;",
    "lt;",
    "\\",
    "*",
    "_",
    "é",
    "&auml;",
    "`",
    " ",
    "[",
    "]",
    "(",
    ")",
    "\n",
  ],
  [
    "\r",
    "\n",
    "\r\n",
    " ",
    "  ",
    "\t",
    "a",
    "\\",
    "> ",
    "- ",
    "```",
    "    ",
    "<div>",
    "|",
    "\v",
    "\f",
  ],
];

const WORDS = [
  "a",
  "b",
  "Text",
  "é",
  "ẞ",
  "ß",
  "日本",
  "𝒳",
  "\u{1df95}",
  "ss",
  "\u00a0",
  "\u3000",
  "\u200d",
  "«",
  "€",
  "İ",
  "e\u0301",
];
const MIDS = [
  "01M7D8DZ2663WP3A037SR2HJH2",
  "01M7D8DZ2RBHGQBYAV7V3789H7",
  "01m7d8dz39amw9npw9na17d4s4",
];
const LABELS = [
  "a",
  "A",
  "b",
  "ß",
  "SS",
  "\u{1df95}",
  "a  b",
  "A\nb",
  "a\\]",
  "x|y",
  "x\\|y",
  "é*",
  "^a",
  "^b",
  "^ß",
];

const INLINE = [
  "*",
  "**",
  "***",
  "_",
  "__",
  "~",
  "~~",
  "~~~",
  "`",
  "``",
  "\\",
  "\\\\",
  "\\|",
  "\\`",
  "|",
  "!",
  "[",
  "]",
  "](",
  ")",
  "<",
  ">",
  "&amp;",
  "&#35;",
  "&#x1F600;",
  "&nope;",
  "&",
  "&copy;",
  "\\*",
  "\\[",
  "\\é",
  '"',
  "'",
  "(",
  ":",
  "#",
  "=",
  "-",
  "^",
  "  ",
  " ",
  "<br>",
  "<b a='x'>",
  "</b>",
  "<!-- c -->",
  "<!--",
  "-->",
  "<?p?>",
  "<!D x>",
  "<![CDATA[x]]>",
  "<![CDATA[x]>",
  "<![CDATA[",
  "]]>",
  "<http://x.y/é>",
  "<a@b.c>",
  "[t](/u)",
  "[t](</u v> 'w')",
  '![i](/u "t")',
  "[](x)",
  "[t]()",
  "[t](/u\n'v')",
  "`x`",
  "`` ` ``",
  "` x `",
  "`x\nText`",
  "`b \\| Text`",
  "*e*",
  "**s**",
  "~~d~~",
  "\u00a0",
  "\t",
  "https://x.y",
];

/** One generator of documents. */
class Writer {
  constructor(below, samples) {
    this.below = below;
    this.samples = samples;
  }

  pick(from) {
    return from[this.below(from.length)];
  }

  chance(percent) {
    return this.below(100) < percent;
  }

  repeat(most, make) {
    return Array.from({ length: 1 + this.below(most) }, () => make());
  }

  label() {
    return this.pick(LABELS);
  }

  /** Inline text, mostly on one line. */
  text(most = 6) {
    const parts = this.repeat(most, () => {
      const kind = this.below(12);
      if (kind < 4) return this.pick(WORDS);
      if (kind < 9) return this.pick(INLINE);
      if (kind === 9) return `${this.pick(["", "!"])}[${this.label()}]`;
      if (kind === 10) return `[${this.text(2)}]${this.pick(["[]", `[${this.label()}]`, "(/u)"])}`;
      return this.pick(["*", "_", "**", "~~", "`"]).repeat(1 + this.below(3));
    });
    return parts.join(this.pick(["", "", " "]));
  }

  table() {
    const columns = 1 + this.below(3);
    const row = (cell, count) => {
      const cells = Array.from({ length: count }, cell);
      const inner = cells.join(this.pick(["|", " | "]));
      return this.chance(80) ? `|${inner}|` : inner;
    };
    const line = (cell) => row(cell, this.chance(80) ? columns : 1 + this.below(4));
    const cell = () => this.text(3).replaceAll("\n", " ");
    return [
      line(cell),
      line(() => this.pick(["-", "---", ":-", "-:", ":-:", " - "])),
      ...this.repeat(3, () => line(cell)),
    ];
  }

  /** The lines of an item of Mara, often with something wrong. */
  item() {
    const mid = this.pick(MIDS);
    const other = this.pick(MIDS);
    const lines = [
      `<a id="${mid}"></a>`,
      "",
      `## ${this.text(2).replaceAll("\n", " ")}`,
      "",
      "| Type | Goal |",
      "| --- | --- |",
    ];
    if (this.chance(20)) lines[2] = "Title\n===";
    if (this.chance(80)) lines.push("| ID | GOAL-A |");
    if (this.chance(70)) lines.push(`| Status | ${this.text(2).replaceAll("\n", " ")} |`);
    if (this.chance(50)) lines.push(`| Satisfies | [X](a.mara.md#${other}) |`);
    lines.push("", this.pick(["", "Body", `See [it](#${other}) and [w](https://x.y/#${other}).`]));
    if (this.chance(40)) lines.splice(this.below(lines.length), 1);
    if (this.chance(30))
      lines.splice(
        this.below(lines.length),
        0,
        this.pick(["", "---", "Text", "<br>", "## H", "| a | b |", "| a |"]),
      );
    return lines;
  }

  html() {
    const name = this.pick([
      "div",
      "script",
      "pre",
      "style",
      "textarea",
      "PRE",
      "b",
      "!--",
      "?",
      "!X",
      "![CDATA[",
    ]);
    const other = this.pick(["div", "script", "pre", "STYLE", "textarea"]);
    const end = this.pick([
      `</${name}>`,
      `</${other}>`,
      `</${name.toUpperCase()}>`,
      "-->",
      "?>",
      ">",
      "]]>",
      "",
    ]);
    const anchor = `<a id="${this.pick(MIDS)}"></a>`;
    return [
      `<${name}${this.pick(["", ">", " a>", " a='b\nc'>"])}`,
      ...this.repeat(3, () => this.pick(["x", "", anchor, ` ${anchor}\t`, end])),
      end,
    ];
  }

  /** The lines of one block, with other blocks inside when it is a container. */
  block(depth) {
    const kind = this.below(depth > 0 ? 20 : 13);
    const fence = this.pick(["```", "~~~", "````"]);
    if (kind < 4) return this.repeat(3, () => this.text());
    if (kind === 4)
      return [
        `${"#".repeat(1 + this.below(7))}${this.pick([" ", "", "\t"])}${this.text(3)}${this.pick(["", " #", " ##  ", "#"])}`,
      ];
    if (kind === 5) return [this.text(2), this.pick(["===", "---", "- - -", "=", "-"])];
    if (kind === 6) return this.table();
    if (kind === 7)
      return [
        `${fence}${this.pick(["", "rs", " a&amp;b\\*", " `"])}`,
        ...this.repeat(3, () => this.pick(["x", "", "  y", "\tz", "```"])),
        this.pick([fence, "", `  ${fence} `]),
      ];
    if (kind === 8)
      return this.repeat(3, () => this.pick(["    x", "\ty", "", "      z", "  \t w"]));
    if (kind === 9) return this.html();
    if (kind === 10) {
      const title = this.pick(["", ' "t"', "\n'v\nw'", " (x", "\n", ' "t" z']);
      return [
        `[${this.label()}]:${this.pick([" ", "", "\n", "\n  "])}${this.pick(["/u", "</u v>", "#x", "&auml;", ""])}${title}`,
      ];
    }
    if (kind === 11) return [this.pick(["---", "***", "_ _ _", "- - -", "--", "* * a"])];
    if (kind === 12) return this.item();
    // The marks of the first line and of the later ones.
    const [first, rest] = this.pick([
      ["> ", "> "],
      [">", ">"],
      ["> ", ">"],
      ["- ", "  "],
      ["* ", "  "],
      ["-   ", "    "],
      ["1. ", "   "],
      ["12) ", "    "],
      ["+\t", "\t"],
      ["[^a]: ", "    "],
      ["[^b]:", "\t"],
      ["- [ ] ", "  "],
      ["- [x]", "  "],
      ["-\n  ", "  "],
      ["1.\n", "   "],
    ]);
    return this.blocks(depth - 1).map((line, index) => {
      if (index === 0) return first + line;
      // A line without its marks goes on lazily or ends the container.
      if (this.chance(12)) return line;
      if (this.chance(6)) return rest.slice(1) + line;
      if (this.chance(6)) return ` ${rest}${line}`;
      return line === "" && this.chance(70) ? rest.trimEnd() : rest + line;
    });
  }

  blocks(depth) {
    const kept = [];
    const lines = [];
    for (const _ of this.repeat(3, () => 0)) {
      // The same block again, after something else.
      const block = kept.length && this.chance(30) ? this.pick(kept) : this.block(depth);
      kept.push(block);
      if (lines.length && this.chance(65)) lines.push(this.pick(["", "", " ", "\t"]));
      lines.push(...block);
    }
    return lines.flatMap((line) => line.split("\n"));
  }

  /** `text` with a few of its bytes changed. */
  changed(text) {
    const characters = Array.from(text);
    for (const _ of this.repeat(3, () => 0)) {
      const at = this.below(characters.length + 1);
      const size = this.below(4);
      const kind = this.below(4);
      if (kind === 0) characters.splice(at, size);
      else if (kind === 1) characters.splice(at, 0, this.pick(this.pick(ALPHABETS)));
      else if (kind === 2) characters.splice(at, 0, ...characters.slice(at, at + size + 1));
      else
        characters.length = Math.min(characters.length, this.chance(30) ? at : characters.length);
    }
    return characters.join("");
  }

  /** The line endings of one document: all the same, or mixed. */
  ended(text) {
    const kind = this.below(10);
    if (kind < 6) return text;
    if (kind === 6) return text.replaceAll("\n", "\r\n");
    if (kind === 7) return text.replaceAll("\n", "\r");
    return text.replaceAll("\n", () => this.pick(["\n", "\r\n", "\r"]));
  }

  document() {
    const kind = this.below(20);
    let text;
    if (kind < 6) {
      const alphabet = this.pick(ALPHABETS);
      text = this.repeat(14, () => this.pick(alphabet)).join("");
      // Definitions far from what they define.
      if (this.chance(20)) text += "\n\n[a]: /u 't'\n[^a]: n\n";
    } else if (kind < 8) {
      // Two pieces that stand alone elsewhere, side by side.
      const cut = (sample) =>
        sample.slice(this.chance(50) ? 0 : this.below(sample.length + 1)).slice(0, 300);
      text = `${cut(this.pick(this.samples))}${this.pick(["", "\n", "\n\n", " "])}${cut(this.pick(this.samples))}`;
    } else text = this.blocks(3).join("\n");
    if (kind > 7 && this.chance(15)) text = `---\n${text}\n---\n${this.item().join("\n")}`;
    if (kind > 7 && this.chance(35)) text = this.changed(text);
    if (this.chance(60)) text += "\n";
    if (this.chance(3)) text = `\u{feff}${text}`;
    const bytes = Buffer.from(this.ended(text));
    // Not UTF-8, cut inside a character or with a byte that starts none.
    if (this.chance(2) && bytes.length) bytes[this.below(bytes.length)] = 0x80 + this.below(128);
    return bytes;
  }
}

/** `count` documents for `seed`, some of them made of `samples`. */
export function generated(seed, count, samples) {
  const writer = new Writer(random(seed), samples);
  return Array.from({ length: count }, () => writer.document());
}
