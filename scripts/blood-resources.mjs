// Writes blood/mara/resources.blood: the texts that the Rust program embeds, from the same files.
//
//   node scripts/blood-resources.mjs
//
// scripts/blood runs it before every command of Blood, so no build or test sees an older text. It
// reads which files a template has, their paths and their order from the Rust source that embeds
// them, and refuses a source that it cannot read in full. An unchanged file keeps its time, and
// Blood its cached verdicts.
//
// @mara implements ADR-GUIDE-IN-BINARY

import fs from "node:fs";
import path from "node:path";

const root = path.join(import.meta.dirname, "..");
const OUTPUT = "blood/mara/resources.blood";
const RUST = "crates/mara/src/cli";
const TEMPLATES = "crates/mara/templates";

const utf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** The text of a file of the repository, with every byte of it. */
function read(file) {
  try {
    return utf8.decode(fs.readFileSync(path.join(root, file)));
  } catch (error) {
    throw new Error(`cannot read ${file}: ${error.message}`, { cause: error });
  }
}

/** The files below `directory`, sorted. Refuses a link, as reference/blood.mjs does. */
function filesOf(directory) {
  return fs
    .readdirSync(path.join(root, directory), { withFileTypes: true })
    .flatMap((entry) => {
      const file = `${directory}/${entry.name}`;
      if (entry.isDirectory()) return filesOf(file);
      if (!entry.isFile()) throw new Error(`${file} is no regular file`);
      return [file];
    })
    .sort();
}

/** The only match of `pattern` in `file`. */
function only(file, pattern) {
  const found = [...read(file).matchAll(pattern)];
  if (found.length !== 1) throw new Error(`${file} matches ${pattern} ${found.length} times`);
  return found[0];
}

/** The text of the string constant `name` in the Rust `file`, written with a leading `\`. */
function rustText(file, name) {
  const [, text] = only(file, new RegExp(`^const ${name}: &str = "\\\\\\n([^"]*)";$`, "gm"));
  // An escape would need Rust's rules.
  if (text.includes("\\")) throw new Error(`${name} of ${file} holds an escape`);
  return text;
}

/** The files of the templates in init.rs, in the order in which they are written. */
function templates() {
  const file = `${RUST}/init.rs`;
  const [, config] = only(
    "crates/mara-engine/src/config.rs",
    /^pub const CONFIG_PATH: &str = "([^"\\]+)";$/gm,
  );
  const [, arms] = only(
    file,
    /^fn template\(name: &str\)[^{]*\{\n {4}match name \{\n([^}]*?) {8}_ => None,\n {4}\}\n\}$/gm,
  );
  const found = arms
    .split("\n")
    .slice(0, -1)
    .flatMap((arm) => {
      const [, name, list] = arm.match(/^ {8}"([a-z]+)" => Some\(([A-Z]+)\),$/) ?? [];
      if (!name) throw new Error(`${file} has a template that this script cannot read: ${arm}`);
      const [, body] = only(file, new RegExp(`^const ${list}: [^=]*= &\\[\\n([^;]*)\\];$`, "gm"));
      const entry =
        /\s*\(\s*(?:"([^"\\]+)"|(CONFIG_PATH)),\s*include_str!\("([^"\\]+)"\),?\s*\),/gy;
      const files = [];
      let read = 0;
      for (const [text, own, , source] of body.matchAll(entry)) {
        files.push({ template: name, path: own ?? config, source: path.posix.join(RUST, source) });
        read += text.length;
      }
      if (body.slice(read).trim()) throw new Error(`${file}: cannot read all of ${list}`);
      return files;
    });
  const named = found.map(({ source }) => source).sort();
  if (JSON.stringify(named) !== JSON.stringify(filesOf(TEMPLATES)))
    throw new Error(`${file} does not embed each file of ${TEMPLATES} once`);
  return found;
}

/** `text` as a literal of Blood, on one line. */
function literal(text) {
  const escapes = { "\\": "\\\\", '"': '\\"', $: "$$", "\n": "\\n" };
  const escaped = text.replace(
    // Nothing invisible stays: neither a control character nor a byte order mark.
    /[\\"$\n]|\p{C}|\p{Zl}|\p{Zp}/gu,
    (char) => escapes[char] ?? `\\u{${char.codePointAt(0).toString(16)}}`,
  );
  return `"${escaped}"`;
}

function generate() {
  const text = (name, about, value) => `/// ${about}\npub const ${name}: str = ${literal(value)}\n`;
  const list = (name, about, type, files) => {
    const rows = files.map(({ source, ...keys }) => {
      const fields = Object.entries({ ...keys, text: read(source) });
      const written = fields.map(([key, value]) => `${key}: ${literal(value)}`);
      return `    ${type} { ${written.join(", ")} },\n`;
    });
    return `/// ${about}\npub const ${name}: [${type}; ${files.length}] = [\n${rows.join("")}]\n`;
  };
  const queries = filesOf("queries").map((file) => ({ path: file, source: file }));
  return [
    `/// Written by scripts/blood-resources.mjs from the files that each text names. Do not edit.
namespace mara.resources

/// A file of the template that \`mara project init\` writes, with its path in the new project.
pub struct TemplateFile { pub template: str, pub path: str, pub text: str }

/// A query, with its path in Mara's repository.
pub struct Query { pub path: str, pub text: str }
`,
    text("GUIDE", `The agent guide: ${RUST}/guide.md.`, read(`${RUST}/guide.md`)),
    text(
      "NO_PROJECT",
      `The guide outside every project: \`NO_PROJECT\` of ${RUST}/guide.rs.`,
      rustText(`${RUST}/guide.rs`, "NO_PROJECT"),
    ),
    text(
      "CATALOG",
      `The built-in grammar catalog: ${RUST}/code/catalog.toml.`,
      read(`${RUST}/code/catalog.toml`),
    ),
    text(
      "REPORTERS",
      `The reporter profiles: ${RUST}/results/reporters.toml.`,
      read(`${RUST}/results/reporters.toml`),
    ),
    list(
      "TEMPLATES",
      "The files of each template, in the order in which they are written.",
      "TemplateFile",
      templates(),
    ),
    list(
      "QUERIES",
      "The queries of this revision. The catalog pins some at an earlier commit, with other bytes.",
      "Query",
      queries,
    ),
  ].join("\n");
}

const output = path.join(root, OUTPUT);
try {
  const text = generate();
  if (!fs.existsSync(output) || !fs.readFileSync(output).equals(Buffer.from(text))) {
    // Complete at once for another run beside this one.
    const next = `${output}.${process.pid}`;
    fs.writeFileSync(next, text);
    fs.renameSync(next, output);
  }
} catch (error) {
  console.error(`scripts/blood-resources.mjs: ${error.message}`);
  process.exitCode = 2;
}
