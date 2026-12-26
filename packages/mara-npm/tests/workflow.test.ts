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
  throw new Error(`no platform is known for the runner image ${image}`);
}

// The steps of a job, from the job's block of the workflow.
function steps(job: string) {
  const block = workflow.match(new RegExp(`^  ${job}:\\n((?:    .*\\n|\\n)*)`, "m"));
  assert.ok(block, `release.yml has no job ${job}`);
  return block[1];
}

// The `os` entries of a job's matrix.
function matrix(job: string) {
  const entries = steps(job).match(/^ {8}os: \[([^\]]*)\]$/m);
  assert.ok(entries, `the job ${job} has no matrix of os`);
  return entries[1].split(",").map((entry) => entry.trim());
}

for (const job of ["build", "verify-install", "registry-check"]) {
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

test("Grammar catalog checks the catalog against its real repositories and cannot pass without it", () => {
  const job = steps("grammar-catalog");
  const catalog = job
    .split(/^      - /m)
    .filter((text) => text.includes("adds_each_catalog_language_from_its_real_repository"));
  assert.equal(catalog.length, 1, "Grammar catalog checks no grammar catalog");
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

// The values that a condition may read. Any other key fails, so that no condition passes on a
// value that only GitHub knows.
const only = <T extends object>(name: string, values: T): T =>
  new Proxy(values, {
    get(target, key) {
      assert.ok(typeof key !== "string" || key in target, `the test sets no ${name}.${String(key)}`);
      return Reflect.get(target, key);
    },
  });

// Whether a job runs, from its `needs` and `if` in the workflow. GitHub adds `success()`, that no
// ancestor failed or was skipped, to a condition without a status function and to a job without `if`.
function runs(job: string, { dryRun, results, dryRunId = "", cancelled = false }: Outcome) {
  const block = steps(job);
  // Folded after `>-`, or on the line of `if:` alone, with no deeper line after it that continues it.
  const found = block.match(/^ {4}if: (?:>-\n((?: {6}.*\n)+)|(.+)\n(?!\n* {5}))/m);
  // A condition in any other form would count as none, or lose its later lines.
  assert.ok(found || !/^ {4}if:/m.test(block), `the test cannot read the condition of ${job}`);
  const [, folded, line = "true"] = found ?? [];
  const condition = (folded ?? line).replace(/\$\{\{|\}\}/g, "").trim();
  const value = new Function(
    "github",
    "inputs",
    "needs",
    "cancelled",
    `return (${condition.replace(/\bneeds\.([a-z-]+)/g, 'needs["$1"]')});`,
  )(
    only("github", { event_name: "workflow_dispatch" }),
    only("inputs", { dry_run: dryRun }),
    only(
      "needs",
      Object.fromEntries(
        needsOf(job).map((name) => [
          name,
          only(`needs.${name}`, {
            result: results[name],
            outputs: only(
              `needs.${name}.outputs`,
              name === "prepare" ? { dry_run_id: dryRunId } : {},
            ),
          }),
        ]),
      ),
    ),
    () => cancelled,
  );
  const status = /\b(cancelled|always|failure|success)\(\)/.test(condition);
  return (
    Boolean(value) &&
    (status || ancestorsOf(job).every((ancestor) => results[ancestor] === "success"))
  );
}

// `before` is the result of the jobs before Dry run, and `jobs` that of single ones among them.
// Unless given, they passed when Dry run ran and were skipped when it was.
for (const [label, expected, outcome] of [
  ["runs after the live run's own Dry run", true, { dry: "success" }],
  ["runs with the dry run that Prepare found", true, { dry: "skipped", dryRunId: "7" }],
  [
    "stays off when the live run's Build failed",
    false,
    { dry: "skipped", before: "success", jobs: { build: "failure", "verify-install": "skipped" } },
  ],
  [
    "stays off when the live run's Grammar catalog failed",
    false,
    { dry: "skipped", before: "success", jobs: { "grammar-catalog": "failure" } },
  ],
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
] as [
  string,
  boolean,
  Partial<Outcome> & {
    prepare?: JobResult;
    dry: JobResult;
    before?: JobResult;
    jobs?: Record<string, JobResult>;
  },
][]) {
  test(`Publish ${label}`, () => {
    const {
      prepare = "success",
      dry,
      before = dry === "skipped" ? "skipped" : "success",
      jobs = {},
      dryRun = false,
      ...rest
    } = outcome;
    const results = {
      prepare,
      "pack-dispatcher": before,
      build: before,
      "grammar-catalog": before,
      "verify-install": before,
      ...jobs,
      "dry-run": dry,
    };
    assert.equal(runs("publish", { dryRun, results, ...rest }), expected);
  });
}

for (const job of ["pack-dispatcher", "build", "grammar-catalog"]) {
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
  ["dry-run", ["verify-install", "grammar-catalog"]],
] as const) {
  test(`${job} runs only after ${before.join(" and ")} passed`, () => {
    assert.deepEqual(needsOf(job), ["prepare", ...before]);
    const passed: Record<string, JobResult> = {
      prepare: "success",
      "pack-dispatcher": "success",
      build: "success",
      "grammar-catalog": "success",
      "verify-install": "success",
    };
    // In a dry run and in a live run that builds its own packages.
    for (const dryRun of [true, false]) {
      assert.equal(runs(job, { dryRun, results: passed }), true);
      for (const name of before) {
        for (const result of ["failure", "cancelled", "skipped"] as const) {
          assert.equal(runs(job, { dryRun, results: { ...passed, [name]: result } }), false);
        }
      }
    }
  });
}

test("no failure of a job or step before Publish is ignored", () => {
  for (const job of ["pack-dispatcher", "build", "grammar-catalog", "verify-install", "dry-run"]) {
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
  const order = [
    "name: npm-dispatcher\n          path: dist/npm\n",
    "name: native-${{ matrix.os }}\n          path: dist/npm\n",
    "run: pnpm nx run mara-npm:verify-install --output-style=static\n",
    'run: .github/scripts/release-tarballs.sh record dist/npm "$RUNNER_TEMP/out" "$OS"\n',
    "uses: actions/upload-artifact@v7\n",
  ].map((text) => block.indexOf(text));
  assert.ok(!order.includes(-1), "Verify install lacks a step");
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
        "grammar-catalog": "skipped",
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
    assert.match(block, /^ +run-id: \$\{\{ needs\.prepare\.outputs\.dry_run_id \}\}$/m);
    assert.match(
      block,
      /^ +artifact-ids: \$\{\{ needs\.prepare\.outputs\.dry_run_artifacts \}\}$/m,
    );
    assert.match(block, /^ {6}actions: read$/m);
  }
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
  const sdk = block.indexOf("uses: ./.github/actions/emscripten");
  assert.ok(sdk !== -1, "Pack dispatcher installs no Emscripten SDK");
  assert.ok(
    sdk < block.indexOf("mara-npm:pack-dispatcher"),
    "the SDK is installed after the packing",
  );
});

for (const job of ["verify-install", "registry-check"]) {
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
