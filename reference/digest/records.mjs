// The records of reference/digest.mjs: lengths and cuts for BLAKE3 itself, texts of digests, and the inputs of
// every key, most of them parts that would give one stream if a length, a number or a mark were missing.

const HEX = "0123456789abcdef";

/** Numbers below a limit, always the same for one seed (Mulberry32). */
function numbers(seed) {
  let state = seed;
  return (limit) => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) % limit;
  };
}

/**
 * A record: a kind and its fields. A number is its digits, `null` an absent digest, and an array the number of
 * its elements, then the fields of each.
 */
export function record(kind, ...values) {
  const fields = [];
  const add = (value) => {
    if (Array.isArray(value)) {
      add(value.length);
      value.forEach((each) => (each instanceof Group ? each.values.forEach(add) : add(each)));
      return;
    }
    const bytes = Buffer.isBuffer(value) ? value : Buffer.from(String(value ?? ""));
    const length = Buffer.alloc(4);
    length.writeUInt32LE(bytes.length);
    fields.push(length, bytes);
  };
  values.forEach(add);
  return { kind: kind.charCodeAt(0), bytes: Buffer.concat(fields) };
}

/** Fields that together are one element of an array. */
class Group {
  constructor(...values) {
    this.values = values;
  }
}
const group = (...values) => new Group(...values);

/** Every way to cut `text` into `count` parts, some of them empty. */
function splits(text, count) {
  if (count === 1) return [[text]];
  return Array.from({ length: text.length + 1 }, (_, at) => at).flatMap((at) =>
    splits(text.slice(at), count - 1).map((rest) => [text.slice(0, at), ...rest]),
  );
}

/** The largest lengths take their own path through BLAKE3: 4 MiB is the most that one stack of batches holds. */
const LONG = [2047, 2048, 2049, 3072, 8192, 31744].concat(
  ...[14, 16, 20, 22].map((power) => [2 ** power - 1, 2 ** power, 2 ** power + 1]),
);

function cuts() {
  const all = [];
  // At every place, for every length up to one chunk and a byte, and a few blocks more.
  for (let length = 0; length <= 1025; length += 1) all.push(record("c", "once", length, 1, 0));
  for (const length of [2047, 2048, 2049, 3072, 8192]) all.push(record("c", "once", length, 1, 0));
  // At every block of a longer one, at every batch of the longest, and a byte to each side.
  all.push(record("c", "once", 31744, 64, 1));
  for (const by of [-1, 0, 1]) all.push(record("c", "once", 2 ** 20 + by, 2 ** 14, 1));
  // Twice, at every pair of places, across two blocks.
  for (const length of [1, 2, 63, 64, 65, 127, 128, 129, 193])
    all.push(record("c", "twice", length, 0, 0));
  // In every way at all: whole short inputs, and the bytes around the end of a block, a chunk and more.
  for (let length = 0; length <= 12; length += 1) all.push(record("c", "every", length, 0, 0));
  for (const start of [58, 122, 1018, 2042, 3066, 4090, 16378])
    all.push(record("c", "every", start + 12, start, 0));
  // In pieces of each size.
  for (const [length, last] of [
    [1025, 1025],
    [3072, 1100],
    [8192, 1100],
    [31744, 1100],
  ])
    all.push(record("c", "pieces", length, 1, last));
  for (const size of [1023, 1024, 1025, 4095, 4096, 4097, 16383, 16384, 16385, 65537])
    all.push(record("c", "pieces", 2 ** 20 + 1, size, size));
  return all;
}

/** A project of two items, whose snapshot the keys of reads need. */
const ITEMS = ["01MAVE7890ZSQFAGAFHH5EFQDG", "01MAVE7890ZSQFAGAFHH5EFQDH"];
const DOCUMENT = ITEMS.map(
  (mid, index) =>
    `<a id="${mid}"></a>\n\n## Item ${index}\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-${index} |\n\nText.\n`,
).join("\n---\n\n");

/**
 * The records of each group: `names` and `distinct`, whether two records that differ must have different
 * answers. SEED gives other random parts and `count` their number for each kind of key.
 */
export function groups(seed, count) {
  const below = numbers(seed);
  const pick = (list) => list[below(list.length)];
  const many = (most, make) => Array.from({ length: below(most + 1) }, make);
  const repeat = (make) => Array.from({ length: count }, make);
  const digest = () => Array.from({ length: 64 }, () => HEX[below(16)]).join("");
  const few = [digest(), "0".repeat(64), `01${"0".repeat(62)}`];
  const known = () => pick(few);
  const absent = () => (below(2) ? known() : null);
  // Lengths and marks as they stand in a stream, so that a part can look like the end of another one.
  const PIECES = ["a", "b", "ab", "é", "\0", "\x01", "\x01\0\0\0", "\x01\0\0\0\0\0\0\0", " ", "\n"];
  const part = () => many(3, () => pick(PIECES)).join("");
  const line = () => pick([1, 2, 255, 256, 65536, 2 ** 32, 2 ** 53 - 1]);
  const problem = (message = part) => group(part(), part(), line(), message());
  const unsigned = () => pick([0, 1, 255, 256, 2 ** 31, 2 ** 32 - 1]);
  const text = "a\0ba";

  const contents = repeat(() => {
    const bytes = Buffer.alloc(below(5000));
    for (let index = 0; index < bytes.length; index += 1) bytes[index] = below(256);
    return record("b", bytes);
  });
  const valid = digest();
  const spellings = [
    ...Array.from({ length: 130 }, (_, length) => valid.repeat(3).slice(0, length)),
    ...Array.from({ length: 128 }, (_, code) => valid.slice(1) + String.fromCharCode(code)),
    ...Array.from({ length: 128 }, (_, code) => String.fromCharCode(code) + valid.slice(1)),
    valid.toUpperCase(),
    ` ${valid}`,
    `${valid}\n`,
    `0x${valid.slice(2)}`,
    `${valid.slice(2)}é`,
    ...repeat(digest),
  ];
  const prefixes = [
    "",
    "blake3:",
    "BLAKE3:",
    "blake3",
    "blake3: ",
    " blake3:",
    "sha256:",
    "blake3:blake3:",
  ];
  const checksums = prefixes.flatMap((prefix) =>
    [valid, valid.toUpperCase(), "", valid.slice(1), `${valid}0`].map((each) => prefix + each),
  );

  const FORMS = {
    bytes: part,
    digest: known,
    optional: absent,
    u32: unsigned,
    u64: () => pick([0, 1, 255, 2 ** 32, 2 ** 53 - 1]),
  };
  const script = (named) => {
    const forms = named ? Object.keys(FORMS) : ["bytes", "digest"];
    const parts = many(6, () => pick(forms)).map((form) => group(form, FORMS[form]()));
    return record("k", named ? 1 : 0, named ? part() : "", named ? unsigned() : 0, parts);
  };

  const listed = (kind, make) =>
    [
      ...[1, 2, 3, 4].flatMap((size) => splits(text, size).map(make)),
      ...repeat(() => make(many(4, part))),
    ].map((values) => record(kind, ...values));

  const triples = (parts) =>
    Array.from({ length: parts.length / 3 }, (_, index) => parts.slice(3 * index, 3 * index + 3));
  const scans = [
    ...splits(text, 6).map((parts) => triples(parts).map((each) => group(1, ...each))),
    ...splits(text, 3).flatMap((parts) => [0, 1, 2].map((kind) => [group(kind, ...parts)])),
    ...repeat(() => many(4, () => group(below(3), part(), part(), part()))),
  ];

  const documents = () =>
    ["a", "ab", "b", "é"]
      .filter(() => below(2))
      .map((path) => group(path, pick([1, 17, 256]), part()));
  const snapshot = () => [absent(), absent(), documents()];
  const reads = [
    ...splits(text, 3).map(([code, path, message]) => [
      known(),
      "p",
      0,
      [group(code, path, 1, message)],
    ]),
    ...repeat(() => [known(), `p${part()}`, below(4), many(3, () => problem())]),
  ].map((values) => record("r", ...values));
  const itemReads = [...splits(text, 2), ...splits(text, 3), ...repeat(() => many(4, part))].map(
    (ids) => {
      const wanted = [...new Set([...ITEMS, ...ids])].sort((a, b) =>
        Buffer.compare(Buffer.from(a), Buffer.from(b)),
      );
      const parts = ["type=0", "field=0", "relation=0", "path=0", `id=${wanted.length}`, ...wanted];
      const project = [absent(), absent(), [group("a.md", 17, DOCUMENT)]];
      return record(
        "i",
        ...project,
        wanted,
        parts,
        many(2, () => problem()),
      );
    },
  );

  const validations = [
    ...[1, 2, 3].flatMap((size) => splits(text, size)).map((request) => [request, [], []]),
    // Absent keys against keys of zeros, at each place.
    ...Array.from({ length: 27 }, (_, code) => [
      ["v"],
      [0, 1, 2].map((place) => [null, few[1], few[2]][Math.floor(code / 3 ** place) % 3]),
      [],
    ]),
    ...splits(text, 4).map(([a, b, c, d]) => [
      ["v"],
      [],
      [group(a, b, 1, "m"), group(c, d, 1, "m")],
    ]),
    ...repeat(() => [many(3, part), many(3, absent), many(3, () => problem(() => "m"))]),
  ].map((values) => record("v", ...values));

  const layers = repeat(() => {
    const files = ["a", "ab", "b", "é"].filter(() => below(2));
    return record(
      "a",
      ...snapshot(),
      files.map((path) => group(path, known(), below(2))),
    );
  });
  const evaluations = repeat(() => {
    const note = () => `// ${below(3)}\n`;
    const others = ["b.dl", "mara.dl"].filter(() => below(2));
    const main = others.map((path) => `.include "${path}"\n`).join("") + note();
    const files = [group("a.dl", main), ...others.map((path) => group(path, note()))];
    const value = () => (below(2) ? group("symbol", part()) : group("number", unsigned()));
    const rows = () => many(3, () => group(many(3, value)));
    const inputs = many(3, () => group(part(), rows()));
    const limits = [unsigned(), pick([0, 1, 2 ** 40]), pick([0, 1, 2 ** 40])];
    return record("e", absent(), files, inputs, many(3, part), ...limits);
  });

  const marks = [null, ...few];
  const lengths = Array.from({ length: 1026 }, (_, length) => length).concat(LONG);
  return [
    { name: "lengths", distinct: true, records: lengths.map((length) => record("n", length)) },
    { name: "contents", distinct: true, records: contents },
    { name: "cuts", records: cuts() },
    { name: "digest-texts", records: spellings.map((each) => record("h", each)) },
    { name: "checksum-texts", records: checksums.map((each) => record("H", each)) },
    {
      name: "parts",
      records: [...repeat(() => script(true)), ...repeat(() => script(false))],
    },
    {
      name: "code-markers",
      distinct: true,
      records: marks.flatMap((grammar) =>
        listed("m", (prefixes) => [prefixes, grammar, few[0]]).slice(0, 200),
      ),
    },
    {
      name: "schema-layer",
      distinct: true,
      records: marks.flatMap((one) => marks.map((other) => record("y", one, other))),
    },
    {
      name: "code-reads",
      distinct: true,
      records: reads.slice(0, 500),
    },
    { name: "item-reads", distinct: true, records: itemReads.slice(0, 500) },
    { name: "query-reads", distinct: true, records: few.map((layer) => record("q", layer)) },
    { name: "validations", distinct: true, records: validations },
    { name: "scans", distinct: true, records: scans.map((inputs) => record("s", inputs)) },
    { name: "ignore-patterns", distinct: true, records: listed("g", (patterns) => [patterns]) },
    { name: "snapshots", distinct: true, records: repeat(() => record("d", ...snapshot())) },
    { name: "code-layers", distinct: true, records: layers },
    { name: "evaluations", distinct: true, records: evaluations },
  ];
}
