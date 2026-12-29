#!/usr/bin/env node
// Writes blood/predicates/breaks_table.blood, the break properties that Blood's regex package lacks
// (ADR-PORT-PREDICATES), from the regex-syntax crate that Cargo.lock names.
//
//   node scripts/break-tables.mjs           writes the table
//   node scripts/break-tables.mjs --check   exits 1 if the committed table is not what it would write
//
// Cargo downloads the crate. This reads the archive in memory, after its checksum, and runs nothing
// of it. No build and no test needs it.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { gunzipSync } from "node:zlib";

const root = path.resolve(import.meta.dirname, "..");
const TABLE = path.join(root, "blood/predicates/breaks_table.blood");
const CRATE = "regex-syntax";
/** The files of the crate with a break property each. */
const PROPERTIES = {
  "grapheme_cluster_break.rs": "Grapheme_Cluster_Break",
  "sentence_break.rs": "Sentence_Break",
  "word_break.rs": "Word_Break",
};
const NAMES = "property_names.rs";
const VALUES = "property_values.rs";

const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");

/** The files of a tar archive, by name. */
function untar(bytes) {
  const files = new Map();
  const text = (from, length) => {
    return bytes
      .subarray(from, from + length)
      .toString("latin1")
      .replace(/\0.*$/s, "");
  };
  for (let at = 0; at + 512 <= bytes.length && bytes[at] !== 0;) {
    const size = Number.parseInt(text(at + 124, 12), 8);
    // An archive of Cargo has short names, so a prefix is all that ustar adds.
    const name = [text(at + 345, 155), text(at, 100)].filter(Boolean).join("/");
    files.set(name, bytes.subarray(at + 512, at + 512 + size));
    at += 512 + Math.ceil(size / 512) * 512;
  }
  return files;
}

/** The locked crate: its version, its checksum and the text of a file of its Unicode tables. */
export function readCrate() {
  const lock = fs.readFileSync(path.join(root, "Cargo.lock"), "utf8");
  const entries = lock.split("[[package]]\n").filter((each) => {
    return each.startsWith(`name = "${CRATE}"\n`);
  });
  if (entries.length !== 1) throw new Error(`Cargo.lock holds ${entries.length} of ${CRATE}`);
  const [version, checksum] = ["version", "checksum"].map((key) => {
    return entries[0].match(new RegExp(`^${key} = "(.+)"$`, "m"))[1];
  });
  const options = { cwd: root, maxBuffer: 2 ** 28 };
  const metadata = execFileSync(
    "cargo",
    ["metadata", "--locked", "--format-version", "1"],
    options,
  );
  const { manifest_path: manifest } = JSON.parse(metadata).packages.find((each) => {
    return each.name === CRATE && each.version === version;
  });
  // registry/src/INDEX/NAME/Cargo.toml comes from registry/cache/INDEX/NAME.crate.
  const [index, name] = manifest.split(path.sep).slice(-3);
  const registry = path.resolve(path.dirname(manifest), "../../..");
  const archive = path.join(registry, "cache", index, `${name}.crate`);
  const bytes = fs.readFileSync(archive);
  if (sha256(bytes) !== checksum)
    throw new Error(`${archive} has the checksum ${sha256(bytes)}, not ${checksum}`);
  const files = untar(gunzipSync(bytes));
  const read = (file) => {
    const found = files.get(`${name}/src/unicode_tables/${file}`);
    if (!found) throw new Error(`${archive} has no ${file}`);
    return found.toString("utf8");
  };
  return { version, checksum, read };
}

const ESCAPES = { "\\r": 13, "\\n": 10, "\\t": 9, "\\0": 0, "\\'": 39, "\\\\": 92 };
function scalar(literal) {
  if (literal.startsWith("\\u{")) return Number.parseInt(literal.slice(3, -1), 16);
  return ESCAPES[literal] ?? literal.codePointAt(0);
}

const LAST = "0123456789ABCDEFGHIJKLMNOPQRSTUV";
const MORE = "abcdefghijklmnopqrstuvwxyzWXYZ+/";
/** A number in five bits for each character, the lowest first. A character of `LAST` ends it. */
function encoded(number) {
  let out = "";
  let rest = number;
  for (; rest > 31; rest >>= 5) out += MORE[rest & 31];
  return out + LAST[rest];
}

/** Ordered ranges as the gap to the last end and the length less one, as Blood's package has them. */
function encodeRanges(ranges) {
  let after = 0;
  return ranges
    .map(([first, last]) => {
      const surrogates = first <= 0xdfff && last >= 0xd800;
      if (first < after || last < first || last > 0x10ffff || surrogates)
        throw new Error(`the range ${first} to ${last} is not in order`);
      const out = encoded(first - after) + encoded(last - first);
      after = last + 1;
      return out;
    })
    .join("");
}

/** The pairs of strings in a table of the crate. */
export const pairsOf = (text) =>
  [...text.matchAll(/\("([^"]+)", "([^"]+)"\)/g)].map(([, from, to]) => [from, to]);
/** The names of the values that the crate knows of a property, with what they stand for. */
export function valuesOf(texts, property) {
  const [, rest] = texts[VALUES].split(`"${property}",\n`);
  return pairsOf(rest.slice(0, rest.indexOf("],\n    ),")));
}
/** The spellings of `name` among `pairs`. */
const spellings = (pairs, name) => pairs.filter(([, to]) => to === name).map(([from]) => from);
/** The values of a file of the crate that have a table, and the ranges of each. */
export function tablesOf(text) {
  const [, listed] = text.match(/BY_NAME.*?= &\[(.*?)\n\];/s);
  return [...listed.matchAll(/\("(\w+)", (\w+)\)/g)].map(([, value, constant]) => {
    const [, body] = text.match(new RegExp(`pub const ${constant}: [^=]*=\\s*&\\[(.*?)\\];`, "s"));
    const literal = String.raw`'(\\u\{[0-9a-f]+\}|\\.|[^\\'])'`;
    const pair = new RegExp(`\\(\\s*${literal},\\s*${literal},?\\s*\\)`, "gu");
    const found = [...body.matchAll(pair)];
    if (!found.length || /[^\s,]/.test(body.replace(pair, "")))
      throw new Error(`the table ${constant} has another form`);
    return [value, found.map(([, first, last]) => [scalar(first), scalar(last)])];
  });
}

/** The source of the table. */
export function generate({ version, checksum, read }) {
  const files = [...Object.keys(PROPERTIES), NAMES, VALUES];
  const texts = Object.fromEntries(files.map((file) => [file, read(file)]));
  const [, unicode] = texts["word_break.rs"].match(/Unicode version: ([\d.]+)\./);
  const rows = Object.entries(PROPERTIES).flatMap(([file, property]) => {
    if (!texts[file].includes(`Unicode version: ${unicode}.`))
      throw new Error(`${file} is not of Unicode ${unicode}`);
    const properties = spellings(pairsOf(texts[NAMES]), property).join(" ");
    const values = valuesOf(texts, property);
    return tablesOf(texts[file]).map(([value, ranges]) => {
      const names = spellings(values, value).join(" ");
      if (!properties || !names) throw new Error(`${property}=${value} has no name`);
      const row = `property: "${properties}", value: "${names}", ranges: "${encodeRanges(ranges)}"`;
      return { ranges, line: `    Break { ${row} },\n` };
    });
  });
  const ranges = rows.flatMap((row) => row.ranges);
  const scalars = ranges.reduce((sum, [first, last]) => sum + last - first + 1, 0);
  return `/// Generated by scripts/break-tables.mjs; do not edit. The values of Grapheme_Cluster_Break,
/// Sentence_Break and Word_Break in Unicode ${unicode}, from these files of ${CRATE} ${version}
/// (sha256 ${checksum}):
${files.map((file) => `/// - ${file} ${sha256(texts[file])}\n`).join("")}///
/// Copyright (c) 1991-2018 Unicode, Inc. See LICENSE-UNICODE, which must stay with this file.
namespace predicates

/// One value: the spellings of its property and its own, in the form of \`loose\`, and its ranges.
struct Break { property: str, value: str, ranges: str }

/// ${rows.length} values, ${ranges.length} ranges, ${scalars} scalars.
const BREAKS: [Break; ${rows.length}] = [
${rows.map((row) => row.line).join("")}]
`;
}

function main() {
  const [mode, ...more] = process.argv.slice(2);
  if (more.length || (mode !== undefined && mode !== "--check"))
    throw new Error("usage: node scripts/break-tables.mjs [--check]");
  const wanted = generate(readCrate());
  if (!mode) fs.writeFileSync(TABLE, wanted);
  else if (fs.readFileSync(TABLE, "utf8") !== wanted) {
    console.error(`${path.relative(root, TABLE)} is not what scripts/break-tables.mjs writes`);
    process.exitCode = 1;
  }
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (error) {
    console.error(`break-tables: ${error.message}`);
    process.exitCode = 2;
  }
}
