// The graphs that reference/cycles.mjs asks about, each on a line of numbers. Everything random comes from
// the seed, so that a run can be repeated.
//
//   C <items> <turned> <edges>, then for each edge <relation> <source> <target> <line>
//   P <relations> <turned> <planned> <rules>, then for each rule <heads> <head>... <atoms> <form> <atom>...
//
// `turned` gives the IDs or names in the opposite order, which must not change what is found. The edges of
// a C are in the order of their rows. `planned` is the rule that has a plan. A form is 0 for an atom, 1 for
// one under a negation and 2 for one in an aggregate.

/** Numbers below a limit, always the same for one seed (Mulberry32). */
function random(seed, stream) {
  let state = Math.imul(seed, 0x9e3779b1) ^ Math.imul(stream + 1, 0x85ebca6b);
  return (limit) => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) % limit;
  };
}

const list = (length, value) => Array.from({ length }, (_, index) => value(index));

/** The lines of an item around its relation rows, as oracle.rs writes it. */
const BEFORE = 8;
const AFTER = 5;

/** The record of `edges`, each [relation, source, target]. */
function relations(items, turned, edges) {
  const rows = list(items, () => []);
  for (const edge of edges) rows[edge[1]].push(edge);
  const parts = [];
  let line = 1;
  for (const [item, own] of rows.entries()) {
    // The second document starts here.
    if (item === Math.ceil(items / 2)) line = 1;
    line += BEFORE;
    for (const [relation, source, target] of own)
      parts.push(`${relation} ${source} ${target} ${line++}`);
    line += AFTER;
  }
  return ["C", items, turned, edges.length, ...parts].join(" ");
}

/** The record of `rules`, each { heads, reads } with the reads as [form, relation]. */
const program = (count, turned, planned, rules) =>
  [
    ["P", count, turned, planned, rules.length],
    ...rules.map(({ heads, reads }) => [heads.length, ...heads, reads.length, ...reads.flat()]),
  ]
    .flat()
    .join(" ");

/** Every directed graph with loops of up to three items, with each edge at most once. */
function every() {
  return [1, 2, 3].flatMap((items) =>
    list(2 ** (items * items), (bits) => {
      const edges = list(items * items, (at) => [2, Math.floor(at / items), at % items]);
      return relations(
        items,
        0,
        edges.filter((_, at) => bits & (2 ** at)),
      );
    }),
  );
}

function shapes() {
  const chain = (items, relation) => list(items - 1, (at) => [relation, at, at + 1]);
  const back = (items) => list(items - 1, (at) => [1, at + 1, at]);
  const rings = (count, size) =>
    list(count * size, (at) => [2, at, at % size === size - 1 ? at - size + 1 : at + 1]);
  // The rings of items of the same remainder, so that their edges alternate.
  const mixed = (count, size) => list(count * size, (at) => [2, at, (at + count) % (count * size)]);
  const ring = (items, relation) => [...chain(items, relation), [relation, items - 1, 0]];
  return [
    [2, []],
    [1, [[0, 0, 0]]],
    // Parallel edges, loops and edges that leave the cycle first.
    [
      4,
      [
        [2, 0, 3],
        [2, 0, 1],
        [2, 0, 1],
        [2, 1, 1],
        [2, 1, 0],
        [2, 1, 0],
        [2, 3, 3],
        [2, 3, 3],
      ],
    ],
    // One cycle through two relations is none.
    [
      2,
      [
        [1, 0, 1],
        [2, 1, 0],
      ],
    ],
    // The same cycles in each relation, which come in the order of the names and not of the rows.
    [3, list(12, (at) => [3 - (at % 4), Math.floor(at / 4), (Math.floor(at / 4) + 1) % 3])],
    ...[9, 10, 11, 12, 25].map((items) => [items, ring(items, 3)]),
    [60, rings(12, 5)],
    [60, mixed(12, 5)],
    // Deep ones, which a recursive search could not take.
    [6000, chain(6000, 1)],
    [6000, back(6000)],
    [3000, ring(3000, 0)],
    [3000, [...back(3000), [1, 0, 2999]]],
  ].flatMap(([items, edges]) => [relations(items, 0, edges), relations(items, 1, edges)]);
}

function randomRelations(seed, count) {
  const below = random(seed, 1);
  return list(count, () => {
    const items = 1 + below(25);
    const several = below(3) === 0 ? 4 : 1;
    const edges = list(below(2 * items + 2), () => [below(several), below(items), below(items)]);
    return relations(items, below(2), edges);
  });
}

function programs() {
  const ring = (size, end) =>
    list(size, (at) => ({ heads: [at], reads: [[0, at === size - 1 ? end : at + 1]] }));
  const wide = list(300, (at) => at);
  return [
    // A fact and its own rule, with every form of the recursive atom.
    ...[0, 1, 2].map((form) =>
      program(2, 0, 1, [
        { heads: [0], reads: [] },
        {
          heads: [0],
          reads: [
            [0, 1],
            [form, 0],
          ],
        },
      ]),
    ),
    // Each recursive atom has its own version of the plan, also those of one relation.
    ...[2, 3, 4].flatMap((count) =>
      [1, count].map((size) =>
        program(size, 0, 0, [
          { heads: [0], reads: list(count, (at) => [0, at % size]) },
          ...list(size, (at) => ({ heads: [at], reads: [[0, 0]] })),
        ]),
      ),
    ),
    // The planned rule is in the ring, or only leads to it.
    program(20000, 0, 0, ring(20000, 0)),
    program(20000, 1, 19999, ring(20000, 0)),
    program(20000, 0, 0, ring(20000, 10000)),
    // One rule with many heads and atoms, all of which another rule reads.
    program(601, 0, 1, [
      { heads: wide, reads: wide.map((at) => [0, 300 + at]) },
      { heads: [300], reads: [[0, 600], ...wide.map((at) => [0, at])] },
    ]),
  ];
}

/** Programs in groups of `ORDERS` that differ in the order of their rules or names alone. */
export const ORDERS = 3;

function randomPrograms(seed, count) {
  const below = random(seed, 2);
  return list(count, () => {
    const relations = 1 + below(10);
    const rules = list(1 + below(2 * relations), (at) => ({
      heads: list(at === 0 ? 1 : 1 + below(2), () => below(relations)),
      reads:
        at > 0 && below(6) === 0
          ? []
          : list(1 + below(4), (atom) => [
              atom > 0 && below(3) === 0 ? 1 + below(2) : 0,
              below(relations),
            ]),
    }));
    const last = rules.length - 1;
    const from = below(rules.length);
    const moved = list(rules.length, (at) => rules[(at + from) % rules.length]);
    return [
      program(relations, 0, 0, rules),
      program(relations, 1, last, rules.toReversed()),
      program(relations, below(2), (rules.length - from) % rules.length, moved),
    ];
  }).flat();
}

/** The groups of records of a run: a name, and lines. */
export const groups = (seed, count) => [
  { name: "every-small-graph", records: every() },
  { name: "shapes", records: shapes() },
  { name: "random-relations", records: randomRelations(seed, count) },
  { name: "programs", records: programs() },
  { name: "random-programs", records: randomPrograms(seed, count) },
];
