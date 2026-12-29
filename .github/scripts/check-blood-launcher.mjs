// Requires that a report of `scripts/blood --json test mara/sandbox` holds every test in
// blood/mara/sandbox/, each run now and passed. Blood itself also exits 0 when a file has no test or
// a verdict came from its store.
//
//   node .github/scripts/check-blood-launcher.mjs REPORT MACHINE
//
// MACHINE is the `uname -m` that the tests must have run on.

import fs from "node:fs";
import path from "node:path";

const [report, machine] = process.argv.slice(2);
const directory = path.join(import.meta.dirname, "../../blood/mara/sandbox");
const problems = [];

/** The names of the tests that the sources declare. */
const declared = fs
  .readdirSync(directory)
  .filter((name) => name.endsWith("_tests.blood"))
  .flatMap((name) => [
    ...fs.readFileSync(path.join(directory, name), "utf8").matchAll(/^test "([^"]+)"/gm),
  ])
  .map(([, title]) => `mara.sandbox.${title}`);

const result = JSON.parse(fs.readFileSync(report, "utf8"));
if (!declared.length) problems.push("blood/mara/sandbox/ declares no test");
if (!Array.isArray(result.choices)) throw new Error("the report has no `choices`");
if (!result.target?.startsWith(`${machine}-`))
  problems.push(`the tests ran for ${result.target}, not for ${machine}`);

const expected = {
  ok: true,
  exit_code: 0,
  picked: declared.length,
  executed: declared.length,
  passed: declared.length,
  cached: 0,
  failed: 0,
  skipped: 0,
  refused: 0,
  omitted: 0,
};
for (const [key, value] of Object.entries(expected))
  if (result[key] !== value) problems.push(`${key} is ${result[key]}, not ${value}`);

const found = new Map(result.choices.map((choice) => [choice.name, choice]));
for (const name of declared) {
  const choice = found.get(name);
  const stop = choice?.observation?.stop;
  if (!choice) problems.push(`not in the report: ${name}`);
  else if (choice.cached !== false) problems.push(`${name}: not run now, but cached`);
  else if (stop !== "Complete")
    problems.push(`${name}: ${choice.refusal || choice.observation?.detail || stop}`);
}
for (const name of found.keys())
  if (!declared.includes(name)) problems.push(`not in blood/mara/sandbox/: ${name}`);

for (const problem of problems) console.error(problem);
if (problems.length) process.exit(1);
console.log(`${declared.length} tests ran and passed for ${result.target}:`);
for (const name of declared) console.log(`  ${name}`);
