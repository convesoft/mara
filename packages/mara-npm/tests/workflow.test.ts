import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { createNxReleaseConfig } from "nx/src/command-line/release/config/config";
import { resolveChangelogRenderer } from "nx/src/command-line/release/utils/resolve-changelog-renderer";
import type { NxJsonConfiguration } from "nx/src/config/nx-json";
import { platforms, root } from "../scripts/packages.mjs";

const workflow = fs.readFileSync(path.join(root, ".github", "workflows", "release.yml"), "utf8");

// The platform that a GitHub-hosted runner image builds for, by its name.
function platformOf(image: string) {
  if (image.startsWith("ubuntu-")) {
    return { os: "linux", cpu: image.endsWith("-arm") ? "arm64" : "x64" };
  }
  if (image.startsWith("macos-")) {
    return { os: "darwin", cpu: image.endsWith("-intel") ? "x64" : "arm64" };
  }
  throw new Error(`no platform is known for the runner image ${image}`);
}

// The `os` entries of a job's matrix, from the job's block of the workflow.
function matrix(job: string) {
  const block = workflow.match(new RegExp(`^  ${job}:\\n((?:    .*\\n|\\n)*)`, "m"));
  assert.ok(block, `release.yml has no job ${job}`);
  const entries = block[1].match(/^ {8}os: \[([^\]]*)\]$/m);
  assert.ok(entries, `the job ${job} has no matrix of os`);
  return entries[1].split(",").map((entry) => entry.trim());
}

for (const job of ["build", "registry-check"]) {
  test(`the matrix of ${job} has a runner for every native package`, () => {
    const covered = matrix(job).map(platformOf);
    for (const platform of platforms) {
      assert.ok(
        covered.some((entry) => entry.os === platform.os && entry.cpu === platform.cpu),
        `${platform.name} (${platform.os} ${platform.cpu}) has no runner in ${job}`,
      );
    }
  });
}

// The steps of a job, from the job's block of the workflow.
function steps(job: string) {
  return workflow.match(new RegExp(`^  ${job}:\\n((?:    .*\\n|\\n)*)`, "m"))?.[1] ?? "";
}

test("release builds resolve the full notice inventory before offline packing", () => {
  for (const [job, triple, target] of [
    ["pack-dispatcher", "wasm32-unknown-unknown", "pack-dispatcher"],
    ["build", '"$(rustc --print host-tuple)"', "pack-native:release"],
  ]) {
    const script = steps(job);
    const resolve = script.indexOf(
      `- run: cargo metadata --format-version 1 --locked --filter-platform ${triple} > /dev/null`,
    );
    assert.ok(resolve >= 0 && resolve < script.indexOf(`pnpm nx run mara-npm:${target}`), job);
  }
});

test("both native builds check the release compilers before packing", () => {
  assert.deepEqual(matrix("build"), ["ubuntu-22.04", "ubuntu-22.04-arm"]);
  const step = steps("build")
    .split(/^      - /m)
    .find((text) => text.includes("mara-npm:pack-native:release"));
  assert.ok(step, "Build packs no native package");
  assert.match(step, /^ +CC: gcc-11$/m);
  assert.match(step, /^ +CXX: g\+\+-11$/m);
  const check = step.slice(0, step.indexOf("pnpm nx run mara-npm:pack-native:release"));
  assert.match(check, /for compiler in "\$CC" "\$CXX"/);
  assert.match(check, /"\$compiler" -v .*grep '\^gcc version 11\\\.'/);
  assert.match(check, /exit 1/);
});

test("Dry run and Tag use the workspace changelog, including recovery", () => {
  assert.match(steps("dry-run"), /^ +run: \.github\/scripts\/release-tag\.sh --dry-run$/m);
  assert.match(steps("tag"), /^ +run: \.github\/scripts\/release-tag\.sh$/m);
});

const author = { name: "Ada Example", email: "ada@example.invalid" };

async function renderNotes(release: NxJsonConfiguration["release"]) {
  const mara = { name: "mara", type: "app" as const, data: { root: "crates/mara" } };
  const { error, nxReleaseConfig } = await createNxReleaseConfig(
    { nodes: { mara }, dependencies: { mara: [] } },
    { mara: [] },
    release,
  );
  assert.equal(error, null);
  // The fields that Nx's types leave optional and its resolved configuration has.
  assert.ok(nxReleaseConfig?.changelog && nxReleaseConfig.groups);
  const { workspaceChangelog, projectChangelogs } = nxReleaseConfig.changelog;
  assert.equal(projectChangelogs, false);
  for (const [name, group] of Object.entries(nxReleaseConfig.groups)) {
    assert.equal(
      group.changelog,
      false,
      `Release group ${name} must use only the workspace changelog`,
    );
  }
  assert.ok(typeof workspaceChangelog === "object");
  assert.ok(typeof workspaceChangelog.createRelease === "object");
  assert.equal(workspaceChangelog.createRelease.provider, "github");
  const Renderer = resolveChangelogRenderer(workspaceChangelog.renderer);
  const lookups: string[][] = [];
  // The parts of the configuration that the renderer reads.
  const config = {
    changes: [{ type: "fix", description: "correct a path", authors: [author] }],
    project: null,
    changelogEntryVersion: "0.4.0",
    changelogRenderOptions: workspaceChangelog.renderOptions,
    conventionalCommitsConfig: nxReleaseConfig.conventionalCommits,
    remoteReleaseClient: {
      remoteReleaseProviderName: "GitHub",
      getRemoteRepoData: () => ({ repo: "fixture" }),
      applyUsernameToAuthors: (authors: Map<string, { email: Set<string> }>) =>
        lookups.push([...(authors.get(author.name)?.email ?? [])]),
    },
  };
  const notes = await new Renderer(
    config as unknown as ConstructorParameters<typeof Renderer>[0],
  ).render();
  return { lookups, notes };
}

test("workspace notes credit authors without looking up or printing commit emails", async () => {
  const { release } = JSON.parse(fs.readFileSync(path.join(root, "nx.json"), "utf8"));
  const defaults = structuredClone(release);
  delete defaults.changelog.workspaceChangelog.renderOptions?.applyUsernameToAuthors;
  const control = await renderNotes(defaults);
  assert.deepEqual(control.lookups, [[author.email]]);

  const { lookups, notes } = await renderNotes(release);
  assert.deepEqual(lookups, []);
  assert.ok(notes.includes(author.name));
  assert.ok(!notes.includes(author.email));
});

test("Pack dispatcher installs the Emscripten SDK before it packs", () => {
  const block = steps("pack-dispatcher");
  const sdk = block.indexOf("uses: ./.github/actions/emscripten");
  assert.ok(sdk !== -1, "Pack dispatcher installs no Emscripten SDK");
  assert.ok(
    sdk < block.indexOf("mara-npm:pack-dispatcher"),
    "the SDK is installed after the packing",
  );
});

for (const job of ["build", "registry-check"]) {
  test(`${job} installs Chromium before the install verification`, () => {
    const block = steps(job);
    const browser = block.indexOf("playwright install --with-deps --no-shell chromium");
    assert.ok(browser !== -1, `${job} installs no Chromium`);
    assert.ok(browser < block.indexOf("mara-npm:verify-install"), `${job} installs it too late`);
  });
}

test("the workflow and its actions set none of the scripts' variables for tests", () => {
  const files = [
    path.join(root, ".github", "workflows", "release.yml"),
    path.join(root, ".github", "actions", "release-tarballs", "action.yml"),
    path.join(root, ".github", "actions", "setup", "action.yml"),
    path.join(root, ".github", "actions", "emscripten", "action.yml"),
  ];
  for (const file of files) {
    const text = fs.readFileSync(file, "utf8");
    for (const name of [
      "NPM_REGISTRY",
      "NPM_REGISTRY_RETRY_SECONDS",
      "RELEASE_POLL_SECONDS",
      "RELEASE_WAIT_SECONDS",
    ]) {
      assert.ok(!text.includes(name), `${path.relative(root, file)} names ${name}`);
    }
  }
});
