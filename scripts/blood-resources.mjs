// Writes blood/mara/resources.blood: the texts that the Rust program embeds, from the same files.
//
//   node scripts/blood-resources.mjs
//
// scripts/blood runs it before every command of Blood, so no build or test sees an older text. It
// reads which files a template has, their paths and their order from the Rust source that embeds
// them, and refuses a source that it cannot read in full. An unchanged file keeps its time, and
// Blood its cached verdicts.
//
// The catalog says which of Mara's own queries it ships, so a missing one stops the build. A query
// that it does not name yet, as while a language is added, is left out with a note.
//
// @mara implements ADR-GUIDE-IN-BINARY

import fs from "node:fs";
import path from "node:path";

const root = path.join(import.meta.dirname, "..");
const OUTPUT = "blood/mara/resources.blood";
const RUST = "crates/mara/src/cli";
const TEMPLATES = "crates/mara/templates";
const CATALOG = `${RUST}/code/catalog.toml`;

const utf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** Refuses a link or another special file at `file` or above it, as reference/blood-workspace.mjs. */
function refuseSpecial(file) {
  const parts = file.split("/");
  for (let end = 1; end <= parts.length; end += 1) {
    const part = parts.slice(0, end).join("/");
    const stat = fs.lstatSync(path.join(root, part));
    if (!stat.isDirectory() && !stat.isFile())
      throw new Error(`${part} is a link or another special file; use a regular file`);
  }
}

/** The text of a file of the repository, with every byte of it. */
function read(file) {
  try {
    refuseSpecial(file);
    return utf8.decode(fs.readFileSync(path.join(root, file)));
  } catch (error) {
    throw new Error(`cannot read ${file}: ${error.message}`, { cause: error });
  }
}

/** The files below `directory` but the hidden ones, sorted: those that a copy of the inputs has. */
function filesOf(directory) {
  refuseSpecial(directory);
  return fs
    .readdirSync(path.join(root, directory), { withFileTypes: true })
    .filter(({ name }) => !name.startsWith("."))
    .flatMap((entry) => {
      const file = `${directory}/${entry.name}`;
      if (entry.isDirectory()) return filesOf(file);
      refuseSpecial(file);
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

/**
 * The settings of each language of the catalog, by its name. Reads only the forms of TOML that the
 * catalog uses: one that it cannot read is an error, so that no query is overlooked.
 */
function catalog() {
  const string = String.raw`"[^"\\]*"`;
  const forms = [
    new RegExp(`^${string}$`),
    new RegExp(`^\\[(?:\\s*${string}\\s*,)*(?:\\s*${string})?\\s*\\]$`),
    new RegExp(`^\\{ [a-z]+ = ${string}(?:, [a-z]+ = ${string})* \\}$`),
  ];
  const settings = {};
  const languages = {};
  // Where the next setting belongs.
  let table = settings;
  const lines = read(CATALOG)
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"));
  for (let index = 0; index < lines.length; index += 1) {
    const unreadable = () => new Error(`${CATALOG}: cannot read \`${lines[index]}\``);
    const header = lines[index].match(/^\[languages(?:\.([a-z0-9_-]+)(\.tests)?)?\]$/);
    if (header) {
      const [, name, tests] = header;
      if (!name) table = {};
      else if (tests) {
        if (!languages[name] || languages[name].tests) throw unreadable();
        table = languages[name].tests = {};
      } else {
        if (languages[name]) throw unreadable();
        table = languages[name] = {};
      }
      continue;
    }
    const [, key, start] = lines[index].match(/^([a-z_]+) = (.+)$/) ?? [];
    if (!key || Object.hasOwn(table, key)) throw unreadable();
    let value = start;
    // An array may take several lines.
    if (start === "[")
      while (!value.endsWith("]") && index + 1 < lines.length) value += lines[(index += 1)];
    if (!forms.some((form) => form.test(value))) throw unreadable();
    table[key] = value;
  }
  return { settings, languages };
}

/** Mara's own queries that the catalog names, each at some commit, as paths of the repository. */
function queries() {
  const { settings, languages } = catalog();
  const strings = (value = "") => [...value.matchAll(/"([^"]*)"/g)].map(([, text]) => text);
  const [own] = strings(settings.tests);
  if (!own || !Object.keys(languages).length) throw new Error(`${CATALOG} names no queries`);
  const base = `${own.replace(/\/+$/, "")}/`;
  const named = Object.entries(languages).flatMap(([language, { tags, tests }]) => {
    const urls = strings(tags);
    if (!urls.length) throw new Error(`${CATALOG}: \`${language}\` has no \`tags\``);
    const files = urls
      .filter((url) => url.startsWith(base))
      .map((url) => {
        const [, file] = url.slice(base.length).match(/^[0-9a-f]{40}\/(.+)$/) ?? [];
        if (file !== `queries/${language}/tags.scm`)
          throw new Error(`${CATALOG}: ${url} is no tags query of \`${language}\``);
        return file;
      });
    return tests === undefined ? files : [...files, `queries/${language}/tests.scm`];
  });
  const unnamed = filesOf("queries").filter(
    (file) => file.endsWith(".scm") && !named.includes(file),
  );
  for (const file of unnamed)
    console.error(`scripts/blood-resources.mjs: left out ${file}, which ${CATALOG} does not name`);
  return named.sort().map((file) => ({ path: file, source: file }));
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
    text("CATALOG", `The built-in grammar catalog: ${CATALOG}.`, read(CATALOG)),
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
      queries(),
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
