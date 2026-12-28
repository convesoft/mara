// .github/scripts/release-npx-check.sh against the registry stub.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, test } from "vitest";
import {
  type RegistryAnswer,
  environment,
  others,
  pack,
  run,
  startRegistry,
  temporaryDirectory,
  version,
} from "./support.ts";

interface NpxOptions {
  answers?: RegistryAnswer[];
  // How many runs of the dispatcher fail, as one does whose native package npm did not serve yet.
  failures?: number;
  waitSeconds?: string;
}

// `ran` has each run of the dispatcher: its arguments, and whether an earlier run had the same
// working directory or npm cache.
async function npxCheck(
  t: TestContext,
  printed: string,
  { answers = [], failures = 0, waitSeconds = "60" }: NpxOptions = {},
) {
  const directory = temporaryDirectory(t);
  const log = path.join(directory, "ran");
  fs.writeFileSync(log, "");
  const program = `const fs = require("node:fs");
const path = require("node:path");
const log = ${JSON.stringify(log)};
const args = process.argv.slice(2);
const left = [".", process.env.npm_config_cache].map((directory) => path.join(directory, "left"));
fs.appendFileSync(log, JSON.stringify({ args, reused: left.some(fs.existsSync) }) + "\\n");
for (const file of left) fs.writeFileSync(file, "");
if (fs.readFileSync(log, "utf8").trim().split("\\n").length <= ${failures}) process.exit(1);
console.log(args.join(" ") === "--version" ? ${JSON.stringify(printed)} : "another command");
`;
  const registry = await startRegistry(t);
  const dispatcher = others.at(-1)!.name;
  registry.add(
    dispatcher,
    { version, bin: { mara: "bin/mara.cjs" } },
    pack(directory, dispatcher, { program }),
  );
  registry.answer(dispatcher, ...answers);
  const env = environment(directory, {
    VERSION: version,
    NPM_REGISTRY: registry.url,
    RELEASE_WAIT_SECONDS: waitSeconds,
  });
  const result = await run("release-npx-check.sh", [], { cwd: directory, env });
  const ran = fs.readFileSync(log, "utf8").split("\n").filter(Boolean);
  return { registry, result, ran: ran.map((line) => JSON.parse(line)) };
}

test("npx runs the dispatcher of the version from the registry", async (t) => {
  const { registry, result } = await npxCheck(t, `mara ${version}`);
  assert.equal(result.status, 0, result.output);
  assert.equal(result.stdout, `mara ${version}\n`);
  assert.ok(
    registry.log.some((line) => line.endsWith(".tgz")),
    registry.log.join("\n"),
  );
});

test("npx is tried again, in an empty directory and cache, while the registry lacks the version", async (t) => {
  for (const failures of [0, 1]) {
    const { result, ran } = await npxCheck(t, `mara ${version}`, {
      answers: Array.from({ length: 5 }, () => ({ status: 404, body: { error: "Not found" } })),
      failures,
    });
    assert.equal(result.status, 0, result.output);
    assert.match(result.stdout, /^(printed: nothing\n)+mara 0\.0\.1\n$/);
    assert.deepEqual(
      ran,
      Array.from({ length: failures + 1 }, () => ({ args: ["--version"], reused: false })),
    );
  }
});

test("npx that prints another version fails once the time is up", async (t) => {
  const { result } = await npxCheck(t, "mara 0.0.0", { waitSeconds: "0" });
  assert.equal(result.status, 1, result.output);
  assert.match(
    result.stdout,
    /printed: mara 0\.0\.0\n::error::npx did not run mara 0\.0\.1 from the registry within 0 seconds/,
  );
});
