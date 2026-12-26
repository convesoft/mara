// .github/scripts/npm-registry.sh against the registry stub: a version is absent only when npm
// says so, and any other answer fails after its tries.

import assert from "node:assert/strict";
import { type TestContext, test } from "vitest";
import {
  type Registry,
  environment,
  natives,
  run,
  sha1,
  startRegistry,
  temporaryDirectory,
  version,
} from "./support.ts";

const name = natives[0].name;

async function read(t: TestContext, setUp: (registry: Registry) => void, ...args: string[]) {
  const directory = temporaryDirectory(t);
  const registry = await startRegistry(t);
  setUp(registry);
  const env = environment(directory, { NPM_REGISTRY: registry.url });
  return { registry, result: await run("npm-registry.sh", args, { cwd: directory, env }) };
}

test("a listed version prints its SHA-1", async (t) => {
  const tarball = Buffer.from("listed");
  const { result } = await read(
    t,
    (registry) => registry.add(name, { version }, tarball),
    "shasum",
    name,
    version,
  );
  assert.equal(result.status, 0, result.output);
  assert.equal(result.stdout, `${sha1(tarball)}\n`);
});

test("a version that the document lacks, or a package that npm does not know, prints nothing", async (t) => {
  const other = await read(
    t,
    (registry) => registry.add(name, { version: "0.0.0" }, Buffer.from("x")),
    "shasum",
    name,
    version,
  );
  assert.equal(other.result.status, 0, other.result.output);
  assert.equal(other.result.stdout, "");
  const unknown = await read(t, () => {}, "shasum", name, version);
  assert.equal(unknown.result.status, 0, unknown.result.output);
  assert.equal(unknown.result.stdout, "");
  const tags = await read(t, () => {}, "dist-tags", name);
  assert.equal(tags.result.status, 0, tags.result.output);
  assert.equal(tags.result.stdout, "{}\n");
});

test("dist-tags prints the package's dist-tags", async (t) => {
  const { result } = await read(
    t,
    (registry) => registry.tags(name, { latest: "0.3.0", next: "0.4.0-rc.1" }),
    "dist-tags",
    name,
  );
  assert.equal(result.status, 0, result.output);
  assert.deepEqual(JSON.parse(result.stdout), { latest: "0.3.0", next: "0.4.0-rc.1" });
});

test("dist-tags reads a document without the field, or with null in it, as no tags", async (t) => {
  for (const fields of [{}, { "dist-tags": null }]) {
    const { registry, result } = await read(
      t,
      (registry) => registry.answer(name, { status: 200, body: { name, versions: {}, ...fields } }),
      "dist-tags",
      name,
    );
    assert.equal(result.status, 0, result.output);
    assert.equal(result.stdout, "{}\n");
    // A second try would get the stub's 404, which also prints `{}`.
    assert.equal(registry.log.length, 1);
  }
});

test("dist-tags fails when the field is false, and never reads it as no tags", async (t) => {
  const answer = { status: 200, body: { name, versions: {}, "dist-tags": false } };
  const { registry, result } = await read(
    t,
    (registry) => registry.answer(name, ...Array.from({ length: 5 }, () => answer)),
    "dist-tags",
    name,
  );
  assert.equal(result.status, 1, result.output);
  assert.equal(result.stdout, "");
  assert.ok(result.stderr.includes(`HTTP 200 without the document of ${name}`), result.stderr);
  assert.equal(registry.log.length, 5);
});

for (const [label, answer] of [
  ["an HTTP 500", { status: 500, body: { error: "internal" } }],
  ["a 404 without npm's document", { status: 404, body: "<html>not found</html>" }],
  [
    "a 200 that is not the package's document",
    { status: 200, body: { name: "other", versions: {} } },
  ],
  [
    "a listed version without a SHA-1",
    { status: 200, body: { name, versions: { [version]: { dist: {} } } } },
  ],
  ["a 200 with an empty body", { status: 200, body: "" }],
  ["a 404 with an empty body", { status: 404, body: "" }],
  [
    "a 200 with a second document",
    { status: 200, body: `{}\n${JSON.stringify({ name, versions: {} })}\n` },
  ],
  ["a 404 with a second document", { status: 404, body: '{}\n{"error":"Not found"}\n' }],
] as const) {
  test(`${label} on every try fails, and is never read as absence`, async (t) => {
    const answers = Array.from({ length: 5 }, () => answer);
    const { registry, result } = await read(
      t,
      (registry) => registry.answer(name, ...answers),
      "shasum",
      name,
      version,
    );
    assert.equal(result.status, 1, result.output);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /try 5 of 5/);
    assert.equal(registry.log.length, 5);
  });
}

test("an error on the first tries is retried", async (t) => {
  const tarball = Buffer.from("retried");
  const { registry, result } = await read(
    t,
    (registry) => {
      registry.add(name, { version }, tarball);
      registry.answer(name, { status: 503, body: {} }, { status: 502, body: {} });
    },
    "shasum",
    name,
    version,
  );
  assert.equal(result.status, 0, result.output);
  assert.equal(result.stdout, `${sha1(tarball)}\n`);
  assert.equal(registry.log.length, 3);
});

test("a failed mktemp is a failed try, and no request is made", async (t) => {
  const directory = temporaryDirectory(t);
  const registry = await startRegistry(t);
  const env = environment(directory, {
    NPM_REGISTRY: registry.url,
    TMPDIR: `${directory}/missing`,
  });
  const result = await run("npm-registry.sh", ["shasum", name, version], { cwd: directory, env });
  assert.equal(result.status, 1, result.output);
  assert.match(result.stderr, /mktemp failed/);
  assert.match(result.stderr, /try 5 of 5/);
  assert.deepEqual(registry.log, []);
});
