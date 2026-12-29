// Prints a line for each crate that PACKAGE needs on any platform, by the lock file LOCK, for
// scripts/native/build.sh: the checksum, the name with the version, and the URL, between tabs.
//
//   crates.mjs LOCK PACKAGE

import { readFileSync } from "node:fs";

const REGISTRY = "registry+https://github.com/rust-lang/crates.io-index";
const [lock, wanted] = process.argv.slice(2);
const packages = readFileSync(lock, "utf8")
  .split("\n[[package]]\n")
  .slice(1)
  .map((text) => {
    const field = (key) => text.match(new RegExp(`^${key} = "(.*)"$`, "m"))?.[1];
    const list = text.match(/^dependencies = \[\n([^\]]*)\]/m)?.[1] ?? "";
    return {
      name: field("name"),
      version: field("version"),
      source: field("source"),
      checksum: field("checksum"),
      dependencies: [...list.matchAll(/"(.*)"/g)].map(([, dependency]) => dependency),
    };
  });

const needed = new Set();
const pending = [wanted];
while (pending.length) {
  // The version stands there only when the lock file has several.
  const [name, version] = pending.pop().split(" ");
  const found = packages.filter(
    (crate) => crate.name === name && (!version || crate.version === version),
  );
  if (found.length !== 1) throw new Error(`${lock} has ${found.length} packages for ${name}`);
  const [crate] = found;
  if (needed.has(crate)) continue;
  if (crate.source !== REGISTRY || !/^[0-9a-f]{64}$/.test(crate.checksum))
    throw new Error(`${lock} pins no crate of crates.io for ${name}`);
  needed.add(crate);
  pending.push(...crate.dependencies);
}
for (const { name, version, checksum } of needed) {
  const file = encodeURIComponent(`${name}-${version}.crate`);
  console.log(`${checksum}\t${name}-${version}\thttps://static.crates.io/crates/${name}/${file}`);
}
