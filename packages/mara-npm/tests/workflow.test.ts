import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { createNxReleaseConfig } from "nx/src/command-line/release/config/config";
import { resolveChangelogRenderer } from "nx/src/command-line/release/utils/resolve-changelog-renderer";
import type { NxJsonConfiguration } from "nx/src/config/nx-json";
import { platforms, root } from "../scripts/packages.mjs";

// A file of `.github` without its comment lines, so that no check finds what a comment disables.
const read = (...names: string[]) =>
  fs.readFileSync(path.join(root, ".github", ...names), "utf8").replace(/^ *#.*\n/gm, "");
const workflow = read("workflows", "release.yml");

// The platform that a GitHub-hosted runner image builds for, by its name.
function platformOf(image: string) {
  if (image.startsWith("ubuntu-")) {
    return { os: "linux", cpu: image.endsWith("-arm") ? "arm64" : "x64" };
  }
  throw new Error(`no platform is known for the runner image ${image}`);
}

// The steps of a job, from the job's block of the workflow.
function steps(job: string) {
  const block = workflow.match(new RegExp(`^  ${job}:\\n((?:    .*\\n|\\n)*)`, "m"));
  assert.ok(block, `release.yml has no job ${job}`);
  return block[1];
}

// The place among the steps of `block`, a job or an action, of the one that has the line among its
// own keys, such as its whole `run`, or its `uses` without the version of an action of a marketplace,
// and these lines among its inputs. The step must run whenever the job does, and its failure must
// fail the job.
function stepAt(block: string, line: string, ...inputs: string[]) {
  const dash = block.match(/^ +steps:\n( +)- /m)?.[1];
  assert.ok(dash, "the block has no steps");
  // The lines at the indentation of the step's keys. Those of a script or an input are deeper.
  const keys = `${dash}  `;
  const all = block
    .split(new RegExp(`^${dash}- `, "m"))
    .slice(1)
    .map((step) => (keys + step).replace(/^( +uses: \S+)@v\d+$/m, "$1"));
  const at = all.findIndex((step) => {
    const given = step.match(new RegExp(`^${keys}with:\\n((?:${keys} .*\\n)*)`, "m"))?.[1] ?? "";
    return (
      step.split("\n").includes(keys + line) &&
      inputs.every((input) => given.split("\n").includes(`${keys}  ${input}`))
    );
  });
  assert.ok(at >= 0, `no step has ${[line, ...inputs].join(" and ")}`);
  assert.doesNotMatch(all[at], new RegExp(`^${keys}(?:if|continue-on-error):`, "m"));
  return at;
}

// The `os` entries of a job's matrix.
function matrix(job: string) {
  const entries = steps(job).match(/^ {8}os: \[([^\]]*)\]$/m);
  assert.ok(entries, `the job ${job} has no matrix of os`);
  return entries[1].split(",").map((entry) => entry.trim());
}

for (const job of ["build", "verify-install", "registry-check"]) {
  test(`the matrix of ${job} has a runner for every native package`, () => {
    assert.match(steps(job), /^ {4}runs-on: \$\{\{ matrix\.os \}\}$/m);
    const covered = matrix(job).map(platformOf);
    for (const platform of platforms) {
      assert.ok(
        covered.some((entry) => entry.os === platform.os && entry.cpu === platform.cpu),
        `${platform.name} (${platform.os} ${platform.cpu}) has no runner in ${job}`,
      );
    }
  });
}

test("release builds resolve the full notice inventory before offline packing", () => {
  for (const [job, triple, pack] of [
    [
      "pack-dispatcher",
      "wasm32-unknown-unknown",
      "run: pnpm nx run mara-npm:pack-dispatcher --output-style=static",
    ],
    // The next test holds this step to its whole script.
    ["build", '"$(rustc --print host-tuple)"', "name: Check GCC and pack the native package"],
  ]) {
    const script = steps(job);
    const resolve = stepAt(
      script,
      `run: cargo metadata --format-version 1 --locked --filter-platform ${triple} > /dev/null`,
    );
    const packing = stepAt(script, pack);
    assert.ok(resolve < packing, job);
  }
});

test("both native builds check the release compilers before packing", () => {
  assert.deepEqual(matrix("build"), ["ubuntu-22.04", "ubuntu-22.04-arm"]);
  const packing = steps("build")
    .split(/^      - /m)
    .filter((text) => text.includes("mara-npm:pack-native:release"));
  assert.equal(packing.length, 1, "Build packs no native package");
  // The whole step, so that no condition skips the check or the packing on one of the platforms.
  assert.equal(
    packing[0].trimEnd(),
    `name: Check GCC and pack the native package
        run: |
          for compiler in "$CC" "$CXX"; do
            "$compiler" -v 2>&1 | grep '^gcc version 11\\.' || {
              echo "Expected GCC 11 for $compiler. Review the bundled runtime notices." >&2
              exit 1
            }
          done
          pnpm nx run mara-npm:pack-native:release --output-style=static
        env:
          CC: gcc-11
          CXX: g++-11
          NX_DAEMON: "false"`,
  );
});

test("Dry run and Tag use the workspace changelog, including recovery", () => {
  assert.match(steps("dry-run"), /^ +run: \.github\/scripts\/release-tag\.sh --dry-run$/m);
  assert.match(steps("tag"), /^ +run: \.github\/scripts\/release-tag\.sh$/m);
});

test("Dry run checks the grammar catalog against its real repositories and cannot pass without it", () => {
  const job = steps("dry-run");
  const catalog = job
    .split(/^      - /m)
    .filter((text) => text.includes("adds_each_catalog_language_from_its_real_repository"));
  assert.equal(catalog.length, 1, "Dry run checks no grammar catalog");
  // The whole step, so that no `if`, `continue-on-error`, `env` or `|| true` bypasses it.
  assert.equal(
    catalog[0].replace(/\s+/g, " ").trim(),
    "name: Check the grammar catalog against its real repositories run: >- " +
      "cargo nextest run --locked --release --package mara --test code --run-ignored only " +
      "--no-tests fail -E 'test(=add::adds_each_catalog_language_from_its_real_repository)'",
  );
  assert.doesNotMatch(job, /continue-on-error/);
  // Ignored, so that local and pull request tests fetch nothing.
  assert.match(
    fs.readFileSync(path.join(root, "crates", "mara", "tests", "code", "add.rs"), "utf8"),
    /^#\[test\]\n#\[ignore = "[^"]*"\]\nfn adds_each_catalog_language_from_its_real_repository\(\)/m,
  );
});

type JobResult = "success" | "failure" | "cancelled" | "skipped";

interface Outcome {
  dryRun: boolean;
  results: Record<string, JobResult>;
  dryRunId?: string;
  cancelled?: boolean;
}

// The jobs that a job names in `needs`.
const needsOf = (job: string) =>
  (steps(job).match(/^ {4}needs: \[?([^\]\n]+)\]?$/m)?.[1] ?? "").split(", ").filter(Boolean);
// Those, and the jobs that they need in turn.
const ancestorsOf = (job: string): string[] => [
  ...new Set(needsOf(job).flatMap((name) => [name, ...ancestorsOf(name)])),
];

// Whether a job runs, from its `needs` and `if` in the workflow. GitHub adds `success()`, that no
// ancestor failed or was skipped, to a condition without a status function and to a job without `if`.
function runs(job: string, { dryRun, results, dryRunId = "", cancelled = false }: Outcome) {
  const [, folded, line = "true"] =
    steps(job).match(/^ {4}if: (?:>-\n((?: {6}.*\n)+)|(.*)\n)/m) ?? [];
  const condition = (folded ?? line).replace(/\$\{\{|\}\}/g, "").trim();
  const value = new Function(
    "github",
    "inputs",
    "needs",
    "cancelled",
    `return (${condition.replace(/\bneeds\.([a-z-]+)/g, 'needs["$1"]')});`,
  )(
    { event_name: "workflow_dispatch" },
    { dry_run: dryRun },
    Object.fromEntries(
      needsOf(job).map((name) => [
        name,
        { result: results[name], outputs: name === "prepare" ? { dry_run_id: dryRunId } : {} },
      ]),
    ),
    () => cancelled,
  );
  const status = /\b(cancelled|always|failure|success)\(\)/.test(condition);
  return (
    Boolean(value) &&
    (status || ancestorsOf(job).every((ancestor) => results[ancestor] === "success"))
  );
}

for (const [label, expected, outcome] of [
  ["runs after the live run's own Dry run", true, { dry: "success" }],
  ["runs with the dry run that Prepare found", true, { dry: "skipped", dryRunId: "7" }],
  ["stays off when the live run's Build failed", false, { dry: "skipped" }],
  ["stays off when the live run's Dry run failed", false, { dry: "failure" }],
  ["stays off when the live run's Dry run was cancelled", false, { dry: "cancelled" }],
  ["stays off when Prepare failed", false, { prepare: "failure", dry: "skipped" }],
  [
    "stays off when Prepare failed after it found a dry run",
    false,
    { prepare: "failure", dry: "skipped", dryRunId: "7" },
  ],
  ["stays off in a cancelled run", false, { dry: "skipped", dryRunId: "7", cancelled: true }],
  ["stays off in a dry run", false, { dry: "success", dryRun: true }],
  [
    "stays off in a dry run whatever it found",
    false,
    { dry: "skipped", dryRunId: "7", dryRun: true },
  ],
] as [string, boolean, Partial<Outcome> & { prepare?: JobResult; dry: JobResult }][]) {
  test(`Publish ${label}`, () => {
    const { prepare = "success", dry, dryRun = false, ...rest } = outcome;
    const results = {
      prepare,
      "pack-dispatcher": dry,
      build: dry,
      "verify-install": dry,
      "dry-run": dry,
    };
    assert.equal(runs("publish", { dryRun, results, ...rest }), expected);
  });
}

for (const job of ["pack-dispatcher", "build"]) {
  test(`${job} starts after Prepare alone, unless Prepare found a dry run`, () => {
    assert.deepEqual(needsOf(job), ["prepare"]);
    const results = { prepare: "success" } as const;
    for (const dryRun of [true, false]) {
      assert.equal(runs(job, { dryRun, results }), true);
    }
    assert.equal(runs(job, { dryRun: false, results, dryRunId: "7" }), false);
  });
}

for (const [job, before] of [
  ["verify-install", ["pack-dispatcher", "build"]],
  ["dry-run", ["verify-install"]],
] as const) {
  test(`${job} runs only after ${before.join(" and ")} passed`, () => {
    assert.deepEqual(needsOf(job), ["prepare", ...before]);
    const passed: Record<string, JobResult> = {
      prepare: "success",
      "pack-dispatcher": "success",
      build: "success",
      "verify-install": "success",
    };
    assert.equal(runs(job, { dryRun: true, results: passed }), true);
    for (const name of before) {
      for (const result of ["failure", "cancelled", "skipped"] as const) {
        assert.equal(runs(job, { dryRun: true, results: { ...passed, [name]: result } }), false);
      }
    }
  });
}

test("no failure of a job or step before Publish is ignored", () => {
  for (const job of ["pack-dispatcher", "build", "verify-install", "dry-run"]) {
    assert.doesNotMatch(steps(job), /continue-on-error/, job);
    assert.doesNotMatch(steps(job), /^ {6,8}(?:- )?if:/m, job);
  }
});

test("Verify install checks the packages of both builds, then records and uploads them", () => {
  const upload = (job: string, name: string, files: string) =>
    steps(job).includes(
      `      - uses: actions/upload-artifact@v7\n        with:\n          name: ${name}\n` +
        `          path: ${files}\n          if-no-files-found: error\n`,
    );
  assert.ok(upload("pack-dispatcher", "npm-dispatcher", "dist/npm/*.tgz"));
  assert.ok(upload("build", "native-${{ matrix.os }}", "dist/npm/*.tgz"));
  assert.ok(upload("verify-install", "npm-${{ matrix.os }}", "${{ runner.temp }}/out/"));
  assert.deepEqual(matrix("verify-install"), matrix("build"));

  const block = steps("verify-install");
  const download = "uses: actions/download-artifact";
  const order = [
    stepAt(block, download, "name: npm-dispatcher", "path: dist/npm"),
    stepAt(block, download, "name: native-${{ matrix.os }}", "path: dist/npm"),
    stepAt(block, "run: pnpm nx run mara-npm:verify-install --output-style=static"),
    stepAt(
      block,
      'run: .github/scripts/release-tarballs.sh record dist/npm "$RUNNER_TEMP/out" "$OS"',
    ),
    stepAt(block, "uses: actions/upload-artifact"),
  ];
  assert.deepEqual(
    order,
    order.toSorted((a, b) => a - b),
  );
  // Dry run, Publish and Tag download `npm-*`, which holds only what Verify install recorded and
  // the dispatcher that it checked.
  assert.doesNotMatch(steps("build"), /^ {10}name: npm-/m);
});

for (const [job, before] of [
  ["registry-check", "publish"],
  ["tag", "registry-check"],
]) {
  test(`${job} runs after ${before} passed, although the reused dry run left jobs skipped`, () => {
    for (const [result, expected] of [
      ["success", true],
      ["failure", false],
      ["skipped", false],
      ["cancelled", false],
    ] as const) {
      const results = {
        prepare: "success",
        "pack-dispatcher": "skipped",
        build: "skipped",
        "verify-install": "skipped",
        "dry-run": "skipped",
        [before]: result,
      } as const;
      assert.equal(runs(job, { dryRun: false, results, dryRunId: "7" }), expected);
    }
  });
}

test("Publish and Tag take the tarballs of the dry run that Prepare found, with read access", () => {
  for (const job of ["publish", "tag"]) {
    const block = steps(job);
    stepAt(
      block,
      "uses: ./.github/actions/release-tarballs",
      "run-id: ${{ needs.prepare.outputs.dry_run_id }}",
      "artifact-ids: ${{ needs.prepare.outputs.dry_run_artifacts }}",
    );
    assert.match(block, /^ {6}actions: read$/m);
  }
  // Without the token the download ignores `run-id`.
  stepAt(
    read("actions", "release-tarballs", "action.yml"),
    "uses: actions/download-artifact",
    "github-token: ${{ inputs.run-id && github.token }}",
    "run-id: ${{ inputs.run-id }}",
    "artifact-ids: ${{ inputs.artifact-ids }}",
  );
});

test("a live run's Prepare looks for the dry run and hands on what it found", () => {
  const block = steps("prepare");
  const step = block
    .split(/^      - /m)
    .find((text) => text.includes("run: .github/scripts/release-find-dry-run.sh"));
  assert.ok(step, "Prepare looks for no dry run");
  assert.match(step, /^ +id: find-dry-run$/m);
  // A dry run that reused another would check nothing.
  assert.match(step, /^ +if: \$\{\{ !inputs\.dry_run \}\}$/m);
  for (const name of ["dry_run_id", "dry_run_artifacts"]) {
    assert.ok(block.includes(`${name}: \${{ steps.find-dry-run.outputs.${name} }}`), name);
  }
  assert.match(block, /^ {6}actions: read$/m);
});

test("Publish looks for the recorded dist-tags without failing or hiding a failure", () => {
  const find = steps("publish")
    .split(/^      - /m)
    .find((text) => text.startsWith("name: Find the dist-tags that an earlier attempt recorded"));
  assert.ok(find, "Publish looks for no recorded dist-tags");
  // A missing `name` is an error of the action; a `pattern` without a match is none.
  assert.match(find, /^ +pattern: dist-tags-before$/m);
  assert.doesNotMatch(find, /^ +name: dist-tags-before$/m);
  assert.doesNotMatch(find, /continue-on-error/);
});

test("the jobs and artifacts have the names that release-find-dry-run.sh reads", () => {
  assert.match(steps("dry-run"), /^ {4}name: Dry run$/m);
  assert.match(steps("publish"), /^ {4}name: Publish$/m);
  assert.match(steps("verify-install"), /^ {4}name: Verify install \(\$\{\{ matrix\.os \}\}\)$/m);
  assert.match(steps("verify-install"), /^ {10}name: npm-\$\{\{ matrix\.os \}\}$/m);
  assert.match(steps("pack-dispatcher"), /^ {10}name: npm-dispatcher$/m);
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
  const sdk = stepAt(block, "uses: ./.github/actions/emscripten");
  const packing = stepAt(block, "run: pnpm nx run mara-npm:pack-dispatcher --output-style=static");
  assert.ok(sdk < packing, "the SDK is installed after the packing");
});

for (const [job, options] of [
  ["verify-install", ""],
  ["registry-check", '"--registry=$VERSION" '],
]) {
  test(`${job} installs Chromium before the install verification`, () => {
    const block = steps(job);
    const browser = stepAt(
      block,
      "run: pnpm exec playwright install --with-deps --no-shell chromium",
    );
    const verification = stepAt(
      block,
      `run: pnpm nx run mara-npm:verify-install ${options}--output-style=static`,
    );
    assert.ok(browser < verification, `${job} installs it too late`);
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
