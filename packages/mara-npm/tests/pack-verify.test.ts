// The install verification compares the installed dispatcher's `docs/` with the checkout's HEAD
// (ADR-BUNDLED-DOCS). Each test packs and verifies in workspaces of its own.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { nativeTarball, pack, verify, version, workspace } from "./pack-support.ts";
import { startRegistry } from "./support.ts";

test("the install verification compares the dispatcher's docs/ with the checkout's HEAD", async (t) => {
  const fixture = workspace(t);
  const packed = await pack(fixture);
  assert.equal(packed.status, 0, packed.stderr);
  nativeTarball(fixture, packed.out);

  // The stand-in binary fails the cases that run mara, but not the dispatcher's.
  const same = await verify(fixture, ["--tarballs", packed.out]);
  for (const { status, failure } of [same.docs, same.files]) {
    assert.equal(status, "passed", failure);
  }

  // HEAD moves on: one page changed, one removed, so the tarball's copy is changed and extra.
  fs.writeFileSync(path.join(fixture.repo, "docs", "[id].md"), "# Changed\n");
  fixture.git("rm", "--quiet", "docs/démarrage.md");
  fixture.git("commit", "--quiet", "--all", "--message", "change");
  const moved = await verify(fixture, ["--tarballs", packed.out]);
  for (const { status, failure } of [moved.docs, moved.files]) {
    assert.equal(status, "failed");
    assert.ok(failure.includes("docs/[id].md differs from the packed commit's"), failure);
    assert.ok(failure.includes("unexpected docs/démarrage.md"), failure);
  }
});

test("with --registry, a docs mismatch at another version names both versions", async (t) => {
  const registry = await startRegistry(t);
  const fixture = workspace(t, {}, "0.0.2");
  // The dispatcher of 0.0.1, from a workspace at 0.0.1 whose pages differ.
  const old = workspace(t);
  fs.writeFileSync(path.join(old.repo, "docs", "index.mara.md"), "# Older\n");
  old.git("commit", "--quiet", "--all", "--message", "older");
  const packed = await pack(old);
  assert.equal(packed.status, 0, packed.stderr);
  registry.add(
    "@convesoft/mara",
    { version, bin: { mara: "bin/mara.cjs" } },
    fs.readFileSync(packed.tarball),
  );

  const { docs, verified } = await verify(
    { ...fixture, env: { ...fixture.env, npm_config_registry: registry.url } },
    [`--registry=${version}`],
  );
  const staged = verified(
    "staged npx fetches both tarballs and runs mara without lifecycle scripts",
  );
  assert.equal(staged.status, "skipped");
  assert.equal(docs.status, "failed");
  assert.ok(
    docs.failure.includes("docs/index.mara.md differs from the packed commit's"),
    docs.failure,
  );
  assert.ok(
    docs.failure.includes(
      `the checkout is at version 0.0.2, not ${version}: run from a checkout of ${version}'s commit`,
    ),
    docs.failure,
  );
});
