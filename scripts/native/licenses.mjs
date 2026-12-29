// Prints the licence texts of every crate in libmara_grammars.a, for scripts/native/build.sh.
//
//   licenses.mjs METADATA TRIPLE MESSAGES
//
// METADATA is what `cargo metadata` said of the build, and MESSAGES what Cargo said while it ran. In both,
// @WORK@ stands for the directory of METADATA, which may have moved since. The texts come from the source directories that
// Cargo compiled, through the generator and the reviewed exceptions of the npm packages, and then from
// the folders inside a crate that those exceptions do not name, such as the lock that tracing-core took
// from spin. It fails for a crate without a licence file, and for one that MESSAGES name but the list
// does not.

import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import {
  souffleLicenses,
  thirdPartyLicenses,
} from "../../packages/mara-npm/scripts/third-party-licenses.mjs";

const [metadata, triple, messages] = process.argv.slice(2);
const work = JSON.stringify(path.dirname(path.resolve(metadata))).slice(1, -1);
const read = (file) => readFileSync(file, "utf8").replaceAll("@WORK@", () => work);
const text = thirdPartyLicenses(
  path.dirname(metadata),
  ["mara-grammars"],
  "0.0.0",
  triple,
  JSON.parse(read(metadata)),
);
// The generator ends with the notices of Soufflé, which is no part of these libraries.
const souffle = souffleLicenses(triple);
if (!text.endsWith(souffle)) throw new Error("the generator no longer ends with Soufflé's notices");
const crates = text.slice(0, -souffle.length);

const listed = new Set([...crates.matchAll(/^- (\S+ \S+): /gm)].map(([, crate]) => crate));
const built = read(messages)
  .split("\n")
  .filter(Boolean)
  .map((line) => JSON.parse(line))
  .filter(({ package_id: id, manifest_path: manifest }) => manifest && id.startsWith("registry+"))
  .map(({ package_id: id, manifest_path: manifest }) => [
    id.slice(id.indexOf("#") + 1).replace("@", " "),
    path.dirname(manifest),
  ]);
const sources = new Map(built.sort(([a], [b]) => (a < b ? -1 : 1)));
const unlisted = [...sources.keys()].filter((crate) => !listed.has(crate));
if (!sources.size || unlisted.length)
  throw new Error(`the list lacks crates of the build: ${unlisted.join(", ") || "all"}`);

const licence = /^(licen[cs]es?|copying|copyright|notice|unlicen[cs]e)($|[-._])/i;
const rule = "=".repeat(80);
let nested = "";
for (const [crate, source] of sources)
  for (const file of readdirSync(source, { recursive: true, withFileTypes: true })) {
    if (!file.isFile() || !licence.test(file.name) || file.name.endsWith(".rs")) continue;
    const name = path.join(file.parentPath, file.name);
    const own = readFileSync(name, "utf8").replace(/\r\n/g, "\n").trimEnd();
    if (!crates.includes(own) && !nested.includes(own))
      nested += `\n${rule}\nUsed by: ${crate}, ${path.relative(source, name)}\n${rule}\n\n${own}\n`;
  }
process.stdout.write(crates + nested);
