import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { readYamlFile } from "nx/src/utils/fileutils";
import { platforms, root } from "../scripts/packages.mjs";

interface Step {
  id?: string;
  name?: string;
  uses?: string;
  run?: string;
  shell?: string;
  if?: unknown;
  with?: Record<string, unknown>;
  env?: Record<string, unknown>;
}

interface Job {
  name: string;
  needs?: string | string[];
  if?: unknown;
  "runs-on": string;
  environment?: string | { name: string; url?: string };
  strategy?: { matrix: Record<string, unknown> };
  permissions?: Record<string, string>;
  outputs?: Record<string, string>;
  defaults?: { run?: Partial<Step> };
  steps: Step[];
}

interface Action {
  outputs?: Record<string, { value: string }>;
  runs: { steps: Step[] };
}

interface Workflow {
  on?: {
    workflow_dispatch?: {
      inputs?: Record<string, Record<string, unknown>>;
    };
  };
  defaults: Job["defaults"];
  env?: Step["env"];
  jobs: Record<string, Job>;
}

const { on, defaults, env, jobs } = readYamlFile<Workflow>(
  path.join(root, ".github", "workflows", "release.yml"),
);
const readAction = (directory: string) =>
  readYamlFile<Action>(path.join(root, directory, "action.yml"));

// The platform that a GitHub-hosted runner image builds for, by its name.
function platformOf(image: string) {
  if (/^ubuntu-[\w.-]+$/.test(image)) {
    return { os: "linux", cpu: image.endsWith("-arm") ? "arm64" : "x64" };
  }
  throw new Error(`no platform is known for the runner image ${image}`);
}

// A line of a checked script that prints one message, with `echo` and plain words, strings and
// variables. `printf` and other expansions can set a variable that the next command reads.
const message =
  /^[ \t]*echo(?:[ \t]+(?:[\w.,:/-]+|"(?:[^"\\`$\n]|\\["\\`$]|\$\w+|\$\{\w+\})*"|'[^'\n]*'))*(?:[ \t]*>&2)?[ \t]*(?:\n|$)/gm;
// `trim` would also drop characters that Bash takes for a part of a word, such as a hard space.
const withoutMessages = (script: string) =>
  script.replace(message, "").replace(/^[ \t\n]+|[ \t\n]+$/g, "");

// The parts of a script that only prints. An expansion starts with the name of a variable and holds
// no quote, parenthesis or other expansion, so it runs no command. GitHub puts the value of an
// expression into the script, in quotes and comments too, so only a plain name stands for a value,
// and none of the step's own `env`. Bash joins a continued line before it reads it, so a line may
// not go on right after a `$`, or before a `#` outside quotes.
const value = String.raw`\{\{ *(?!env\b)[\w.-]+ *\}\}`;
const otherExpression = new RegExp(String.raw`\$(?=\{\{)(?!${value})`);
const expansion = String.raw`\$(?:\w+|\{[!#]?\w+(?:[-:+=?#%/^,][^{}()"'\`$\\@]*)?\}|${value}|(?=[\s"]|$))`;
const parts = new RegExp(
  [
    String.raw`(?<space>[ \t]+)`,
    String.raw`(?<comment>#.*)`,
    String.raw`(?<redirect>1?>&2(?=[\s;&|]|$))`,
    String.raw`(?<separator>\n|;|&&|\|\|)`,
    String.raw`(?<word>(?:[^\s\\"'\`$|&;<>()]|\\(?!\n#)[^]|${expansion}|"(?:[^"\\\`$]|\\[^]|${expansion})*"|'[^']*')+)`,
  ].join("|"),
  "y",
);

// Whether `printf` only prints with a word as its format. With `-v` or `%n` it sets a variable, and
// runs a command in the subscript of its name. So the format is one plain word or string without a
// variable, which could hold either, and starts with a `-` only after `--`.
function onlyFormats(word: string, afterDashes: boolean) {
  const format = word
    .match(/^(?:'([^']*)'|"([^"$`]*)"|([^\s"'$`{}*?[\]~]+))$/)
    ?.slice(1)
    .join("");
  return (
    format !== undefined &&
    (afterDashes || !/^\\?-/.test(format)) &&
    !/%[-+ #\d.*'\\]*[hlLjzt]*n/.test(format.replaceAll("%%", ""))
  );
}

// Whether a step does nothing but print to the log. This is no shell parser: it knows `echo` and
// `printf`, their separators, comments, braces and the redirect to standard error, and takes a
// script with anything else, or for another shell, for one that does something.
function onlyPrints({ run, shell = "bash" }: Step) {
  if (typeof run !== "string" || shell !== "bash" || otherExpression.test(run)) {
    return false;
  }
  let expected: "command" | "format" | "format after --" | "argument" | "separator" = "command";
  let previous = "";
  parts.lastIndex = 0;
  while (parts.lastIndex < run.length) {
    const found = parts.exec(run)?.groups;
    if (!found) {
      return false;
    }
    const word = found.word?.replaceAll("\\\n", "");
    // Right before a redirect, a number or a name in braces is its descriptor and no word.
    if (found.redirect && /^(?:\d+|\{.*\})$/.test(previous)) {
      return false;
    }
    previous = word ?? "";
    if (found.separator) {
      expected = "command";
    } else if (word && expected === "command" && word !== "{") {
      if (word !== "echo" && word !== "printf" && word !== "}") {
        return false;
      }
      expected = word === "echo" ? "argument" : word === "printf" ? "format" : "separator";
    } else if (word === "--" && expected === "format") {
      expected = "format after --";
    } else if (word && (expected === "format" || expected === "format after --")) {
      if (!onlyFormats(word, expected === "format after --")) {
        return false;
      }
      expected = "argument";
    } else if (word && expected === "separator") {
      return false;
    }
  }
  return true;
}

// GitHub passes every value of `with` and `env` as a string, and refuses a list or a map.
const strings = (values: Record<string, unknown> = {}) =>
  Object.fromEntries(
    Object.entries(values).map(([key, value]) => [
      key,
      typeof value === "object" ? value : String(value),
    ]),
  );

// What a step does: all its keys but its `id` and `name`, without the messages of its script. An
// action of a marketplace may have any version, except the upload, which must match the download of
// another job. That is no string here, so that no reference in the workflow is taken for it.
function effect({ id: _id, name: _name, uses, run, ...step }: Step) {
  const action = uses?.match(/^(?!\.\/|actions\/upload-artifact@)(.+)@v\d+(?:\.\d+)*$/)?.[1];
  return {
    ...step,
    uses: action ? { anyVersionOf: action } : uses,
    run: run && withoutMessages(run),
    with: strings(step.with),
    env: strings(step.env),
  };
}

// Every value of a step or job, one per line.
const text = (value: unknown): string =>
  typeof value === "object" && value !== null
    ? Object.values(value).map(text).join("\n")
    : String(value);

// Whether a step has the words of a checked one, outside a script that only prints. Only a step
// with an action does the work of an action.
function mentions({ id: _id, name: _name, ...step }: Step, [words, expected]: Checked) {
  const other = expected.uses !== undefined && step.uses === undefined;
  const { run: _run, ...rest } = step;
  return !other && text(onlyPrints(step) ? rest : step).includes(words);
}

// A step that a test checks, and the words by which it is found, whatever its name and place.
type Checked = [words: string, expected: Step];

// The place of the first step that has the words. It must do what the expected one does and nothing
// else, so that no `if`, `continue-on-error`, `shell` or other input changes it, and no other step
// does its work before it.
function stepAt(all: Step[], checked: Checked) {
  const [words, expected] = checked;
  const at = all.findIndex((step) => mentions(step, checked));
  assert.ok(at >= 0, `no step has ${words}`);
  assert.deepEqual(effect(all[at]), effect(expected), `the step with ${words} does something else`);
  return at;
}

// The steps of a job, each script with the shell and directory that it gets from the defaults. The
// first entry stands for the rest of the job, so that a checked command in one of its variables,
// which an early step can run, is found before the steps.
function stepsOf(job: string) {
  assert.ok(jobs[job], `release.yml has no job ${job}`);
  const { steps, name: _name, ...rest } = jobs[job];
  return [
    { env: { workflow: text(env), job: text(rest) } },
    ...steps.map((step) =>
      step.run === undefined ? step : { ...defaults?.run, ...rest.defaults?.run, ...step },
    ),
  ];
}

// Requires the steps in this order, with any others around them.
function assertInOrder(all: Step[], ...checked: Checked[]) {
  const places = checked.map((entry) => stepAt(all, entry));
  assert.deepEqual(
    places,
    places.toSorted((a, b) => a - b),
    `the order is not ${checked.map(([words]) => words).join(", ")}`,
  );
}

const script = (words: string, run: string, env?: Step["env"]): Checked => [
  words,
  { shell: "bash", run, env },
];
const upload = (words: string, name: string, files: string): Checked => [
  words,
  {
    uses: "actions/upload-artifact@v7",
    with: { name, path: files, "if-no-files-found": "error" },
  },
];
const download = (name: string): Checked => [
  name,
  { uses: "actions/download-artifact@v8", with: { name, path: "dist/npm" } },
];

const inventory = (triple: string) =>
  script(
    `--filter-platform ${triple}`,
    `cargo metadata --format-version 1 --locked --filter-platform ${triple} > /dev/null`,
  );
const packDispatcher = script(
  "mara-npm:pack-dispatcher",
  "pnpm nx run mara-npm:pack-dispatcher --output-style=static",
  { NX_DAEMON: "false" },
);
// The whole script, so that nothing skips the check of the compilers on one of the platforms.
const packNative = script(
  "mara-npm:pack-native",
  `for compiler in "$CC" "$CXX"; do
  "$compiler" -v 2>&1 | grep '^gcc version 11\\.' || {
    exit 1
  }
done
pnpm nx run mara-npm:pack-native:release --output-style=static`,
  { CC: "gcc-11", CXX: "g++-11", NX_DAEMON: "false" },
);
const chromium = script(
  "playwright install --with-deps --no-shell chromium",
  "pnpm exec playwright install --with-deps --no-shell chromium",
);
const verifyPacked = script(
  "mara-npm:verify-install",
  "pnpm nx run mara-npm:verify-install --output-style=static",
  { NX_DAEMON: "false" },
);
const npxCheck = script("release-npx-check.sh", ".github/scripts/release-npx-check.sh", {
  VERSION: "${{ needs.prepare.outputs.version }}",
});
const verifyPublished = script(
  "mara-npm:verify-install",
  'pnpm nx run mara-npm:verify-install "--registry=$VERSION" --output-style=static',
  { NX_DAEMON: "false", VERSION: "${{ needs.prepare.outputs.version }}" },
);
const checkoutWithTags: Checked = [
  "actions/checkout",
  {
    uses: "actions/checkout@v7",
    with: {
      ref: "${{ needs.prepare.outputs.sha }}",
      "fetch-depth": 0,
      "fetch-tags": true,
    },
  },
];
const setupAction: Checked = ["./.github/actions/setup", { uses: "./.github/actions/setup" }];
const stageTarballs = script(
  "sha256sum --check --strict SHA256SUMS",
  `rm -rf dist/npm
mkdir -p dist/npm
cp -- "$DIRECTORY"/*.tgz "$DIRECTORY"/SHA256SUMS dist/npm/
(cd dist/npm && sha256sum --check --strict SHA256SUMS)`,
  { DIRECTORY: "${{ steps.tarballs.outputs.directory }}" },
);

// The `os` entries of a job's matrix, which nothing else in the matrix adds to or excludes.
function matrix(job: string) {
  const { os, ...others } = jobs[job].strategy?.matrix ?? {};
  assert.ok(Array.isArray(os), `the job ${job} has no matrix of os`);
  assert.deepEqual(others, {}, `the matrix of ${job} has more than os`);
  return os as string[];
}

test("workflow_dispatch accepts only dry_run", () => {
  const inputs = on?.workflow_dispatch?.inputs;
  assert.ok(inputs, "release.yml has no workflow_dispatch inputs");
  assert.deepEqual(Object.keys(inputs), ["dry_run"]);
  assert.equal(inputs.dry_run.default, true);
  assert.equal(inputs.dry_run.type, "boolean");
});

for (const job of ["build", "verify-install", "registry-check"]) {
  test(`the matrix of ${job} has a runner for every native package`, () => {
    assert.equal(jobs[job]["runs-on"], "${{ matrix.os }}", `${job} does not run on its matrix`);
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
    ["pack-dispatcher", "wasm32-unknown-unknown", packDispatcher],
    ["build", '"$(rustc --print host-tuple)"', packNative],
  ] as const) {
    assertInOrder(stepsOf(job), inventory(triple), pack);
  }
});

test("both native builds check the release compilers before packing", () => {
  assert.deepEqual(matrix("build"), ["ubuntu-22.04", "ubuntu-22.04-arm"]);
  stepAt(stepsOf("build"), packNative);
});

test("Dry run stages dist/npm from release-tarballs and dry-runs dev release publish on main", () => {
  assert.deepEqual(jobs["dry-run"].permissions, { contents: "read" });
  assertInOrder(
    stepsOf("dry-run"),
    checkoutWithTags,
    setupAction,
    [
      "./.github/actions/release-tarballs",
      {
        uses: "./.github/actions/release-tarballs",
        with: {
          packages: "${{ needs.prepare.outputs.packages }}",
        },
      },
    ],
    stageTarballs,
    [
      "dev release publish --dry-run",
      {
        shell: "bash",
        if: "github.ref == 'refs/heads/main'",
        env: { GH_TOKEN: "${{ github.token }}" },
        run: "dev release publish --dry-run",
      },
    ],
  );
});

test("Publish runs dev release publish in the release environment with staged tarballs", () => {
  assert.equal(jobs.tag, undefined);
  assert.deepEqual(jobs.publish.environment, {
    name: "release",
    url: "https://www.npmjs.com/package/@convesoft/mara/v/${{ needs.prepare.outputs.version }}",
  });
  assert.deepEqual(jobs.publish.permissions, {
    contents: "write",
    actions: "read",
    "id-token": "write",
  });
  assertInOrder(
    stepsOf("publish"),
    checkoutWithTags,
    setupAction,
    [
      "./.github/actions/release-tarballs",
      {
        uses: "./.github/actions/release-tarballs",
        with: {
          packages: "${{ needs.prepare.outputs.packages }}",
          "run-id": "${{ needs.prepare.outputs.dry_run_id }}",
          "artifact-ids": "${{ needs.prepare.outputs.dry_run_artifacts }}",
        },
      },
    ],
    stageTarballs,
    script(
      'git ls-remote origin "refs/tags/v$VERSION"',
      `set -euo pipefail
remote=$(git ls-remote origin "refs/tags/v$VERSION" "refs/tags/v$VERSION^{}")
if [ -n "$remote" ]; then
  commit=$(awk -v peeled="refs/tags/v$VERSION^{}" '$2 == peeled { print $1 }' <<<"$remote")
  commit=\${commit:-$(awk '{ print $1; exit }' <<<"$remote")}
  if [ "$commit" != "$SHA" ]; then
    exit 1
  fi
fi`,
      {
        SHA: "${{ needs.prepare.outputs.sha }}",
        VERSION: "${{ needs.prepare.outputs.version }}",
      },
    ),
    script("dev release publish", "dev release publish", {
      GH_TOKEN: "${{ github.token }}",
    }),
    script(
      'gh api "repos/$GH_REPO/releases/tags/v$VERSION"',
      `set -euo pipefail
release=$(gh api "repos/$GH_REPO/releases/tags/v$VERSION")
if [ "$(jq -r '.draft' <<<"$release")" != false ]; then
  exit 1
fi
cd dist/npm
shopt -s nullglob
files=(*.tgz SHA256SUMS)
if [ "\${#files[@]}" -lt 2 ]; then
  exit 1
fi
for file in "\${files[@]}"; do
  expected="sha256:$(sha256sum "$file" | cut -d ' ' -f 1)"
  actual=$(jq -r --arg name "$file" \\
    '[.assets[] | select(.name == $name and .state == "uploaded") | .digest // ""] | first // ""' \\
    <<<"$release")
  if [ "$actual" != "$expected" ]; then
    exit 1
  fi
done`,
      {
        GH_TOKEN: "${{ github.token }}",
        GH_REPO: "${{ github.repository }}",
        VERSION: "${{ needs.prepare.outputs.version }}",
      },
    ),
  );
  // The second step reads the directory that the first fills.
  assertInOrder(
    readAction(".github/actions/release-tarballs").runs.steps,
    [
      "actions/download-artifact",
      {
        uses: "actions/download-artifact@v8",
        with: {
          // Without the token the download ignores `run-id`.
          "github-token": "${{ inputs.run-id && github.token }}",
          "run-id": "${{ inputs.run-id }}",
          "artifact-ids": "${{ inputs.artifact-ids }}",
          pattern: "npm-*",
          path: "${{ runner.temp }}/npm",
          "merge-multiple": true,
        },
      },
    ],
    script(
      "release-tarballs.sh",
      '"$GITHUB_WORKSPACE/.github/scripts/release-tarballs.sh" collect "$DIRECTORY"',
      { PACKAGES: "${{ inputs.packages }}", DIRECTORY: "${{ runner.temp }}/npm" },
    ),
  );
});

test("Grammar catalog checks the catalog against its real repositories and cannot pass without it", () => {
  const name = "adds_each_catalog_language_from_its_real_repository";
  const all = stepsOf("grammar-catalog");
  // The whole step, so that no `if`, `continue-on-error`, `env` or `|| true` bypasses it.
  const catalog = script(
    name,
    "cargo nextest run --locked --release --package mara --test code --run-ignored only " +
      `--no-tests fail -E 'test(=add::${name})'`,
  );
  stepAt(all, catalog);
  assert.equal(all.filter((step) => mentions(step, catalog)).length, 1);
  assert.doesNotMatch(JSON.stringify(jobs["grammar-catalog"]), /"continue-on-error":/);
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
function needsOf(job: string) {
  const needs = [jobs[job].needs ?? []].flat();
  assert.ok(
    needs.every((name) => typeof name === "string"),
    `the needs of ${job} are no names`,
  );
  return needs;
}
// Those, and the jobs that they need in turn.
const ancestorsOf = (job: string): string[] => [
  ...new Set(needsOf(job).flatMap((name) => [name, ...ancestorsOf(name)])),
];

// The values that a condition may read. Any other key fails, so that no condition passes on a
// value that only GitHub knows.
const only = <T extends object>(name: string, values: T): T =>
  new Proxy(values, {
    get(target, key) {
      assert.ok(
        typeof key !== "string" || key in target,
        `the test sets no ${name}.${String(key)}`,
      );
      return Reflect.get(target, key);
    },
  });

// Whether a job runs, from its `needs` and `if` in the workflow. GitHub adds `success()`, that no
// ancestor failed or was skipped, to a condition without a status function and to a job without `if`.
function runs(job: string, { dryRun, results, dryRunId = "", cancelled = false }: Outcome) {
  const { if: written = true } = jobs[job];
  // An empty condition would count as none, and GitHub refuses a list.
  assert.ok(
    typeof written !== "object" && written !== "",
    `the test cannot read the condition of ${job}`,
  );
  const condition = String(written)
    .replace(/\$\{\{|\}\}/g, "")
    .trim();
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

// Publish reads the results of these two jobs alone. Every job before Dry run reaches Publish
// through Dry run.
test("Publish waits for Prepare and Dry run alone", () => {
  assert.deepEqual(needsOf("publish"), ["prepare", "dry-run"]);
});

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
      "grammar-catalog": dry,
      "verify-install": dry,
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
    assert.doesNotMatch(JSON.stringify(jobs[job]), /"continue-on-error":/, job);
    for (const step of jobs[job].steps) {
      if (!("if" in step)) {
        continue;
      }
      assert.equal(job, "dry-run", `${job} has a conditional step`);
      assert.equal(step.if, "github.ref == 'refs/heads/main'");
      assert.equal(step.run && withoutMessages(step.run), "dev release publish --dry-run");
    }
  }
});

test("Verify install checks the packages of both builds, then records and uploads them", () => {
  stepAt(stepsOf("pack-dispatcher"), upload("npm-dispatcher", "npm-dispatcher", "dist/npm/*.tgz"));
  const native = "native-${{ matrix.os }}";
  stepAt(stepsOf("build"), upload(native, native, "dist/npm/*.tgz"));
  assert.deepEqual(matrix("verify-install"), matrix("build"));
  assertInOrder(
    stepsOf("verify-install"),
    download("npm-dispatcher"),
    download(native),
    verifyPacked,
    script(
      "release-tarballs.sh",
      '.github/scripts/release-tarballs.sh record dist/npm "$RUNNER_TEMP/out" "$OS"',
      { PACKAGES: "${{ needs.prepare.outputs.packages }}", OS: "${{ matrix.os }}" },
    ),
    upload("actions/upload-artifact", "npm-${{ matrix.os }}", "${{ runner.temp }}/out/"),
  );
  // Dry run and Publish download `npm-*`, which holds only what Verify install recorded and the
  // dispatcher that it checked.
  assert.ok(!stepsOf("build").some((step) => String(step.with?.name).startsWith("npm-")));
});

test("registry-check runs after publish passed, although the reused dry run left jobs skipped", () => {
  assert.deepEqual(needsOf("registry-check"), ["prepare", "publish"]);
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
      publish: result,
    } as const;
    assert.equal(runs("registry-check", { dryRun: false, results, dryRunId: "7" }), expected);
  }
});

test("Registry check runs release-npx-check.sh and verify-install after Chromium", () => {
  assertInOrder(stepsOf("registry-check"), npxCheck, chromium, verifyPublished);
});

// The outputs of the commands that write any. Another command, or an action of a marketplace, needs
// its own line here before the workflow reads an output of it.
const written: Record<string, string[]> = {
  ".github/scripts/release-prepare.sh": ["sha", "version", "packages"],
  ".github/scripts/release-find-dry-run.sh": ["dry_run_id", "dry_run_artifacts"],
  '"$GITHUB_WORKSPACE/.github/scripts/release-tarballs.sh" collect "$DIRECTORY"': ["directory"],
};

// Whether a step has an output: its local action declares it, or its command writes it. A step that
// never runs has none.
function hasOutput({ uses, run = "", if: condition }: Step, output: string) {
  if (/^(?:\$\{\{)?\s*(?:false|!\s*true)\s*(?:\}\})?$/.test(String(condition))) {
    return false;
  }
  return uses
    ? uses.startsWith("./") && output in (readAction(uses).outputs ?? {})
    : Boolean(written[withoutMessages(run)]?.includes(output));
}

// The references to an output of a step in the expressions of `value`, which must name one of
// `steps` that has it. A string in an expression is no reference.
function assertOutputs(value: unknown, steps: Step[], where: string) {
  const expressions = text(value).match(/\$\{\{(?:'[^']*'|[^'])*?\}\}/g) ?? [];
  for (const [reference, id, output] of expressions
    .join("\n")
    .replace(/'[^']*'/g, "''")
    .matchAll(/\bsteps\.([\w-]+)\.outputs\.([\w-]+)/g)) {
    const step = steps.find((entry) => entry.id === id);
    assert.ok(step, `${where} reads ${reference}, but no step before it has that id`);
    assert.ok(
      hasOutput(step, output),
      `${where} reads ${reference}, which that step does not have`,
    );
  }
}

test("every output of a step that the workflow and the tarball action read is one of a step before", () => {
  const { runs: composite, outputs } = readAction(".github/actions/release-tarballs");
  for (const [where, all, results] of [
    ...Object.entries(jobs).map(([job, { steps, outputs }]) => [job, steps, outputs] as const),
    ["release-tarballs", composite.steps, outputs] as const,
  ]) {
    // GitHub refuses any other id, and two that differ only in case.
    const ids = all.flatMap(({ id }) => (id === undefined ? [] : [id]));
    for (const id of ids) {
      assert.match(id, /^[A-Za-z_][\w-]*$/, `${where} has a step with an invalid id`);
    }
    const distinct = new Set(ids.map((id) => id.toLowerCase()));
    assert.equal(distinct.size, ids.length, `${where} has two steps with one id: ${ids}`);
    assertOutputs(results, all, `the outputs of ${where}`);
    all.forEach((step, at) => {
      // An `if` is an expression without the braces too.
      const read = [step, `\${{ ${step.if} }}`];
      assertOutputs(read, all.slice(0, at), `step ${at + 1} of ${where}`);
    });
  }
});

test("a live run's Prepare looks for the dry run and hands on what it found", () => {
  assert.equal(runs("prepare", { dryRun: false, results: {} }), true);
  const all = stepsOf("prepare");
  // The step that runs the script, and none that only names it, such as a check of its syntax.
  const command = ".github/scripts/release-prepare.sh";
  const prepare = all.find(({ run }) => run && withoutMessages(run) === command);
  assert.ok(prepare, `no step runs ${command}`);
  const [, prepares] = script(command, command, {
    DRY_RUN: "${{ inputs.dry_run }}",
    REF: "${{ github.ref }}",
  });
  assert.deepEqual(effect(prepare), effect(prepares));
  const [words, find] = script(
    "release-find-dry-run.sh",
    ".github/scripts/release-find-dry-run.sh",
    {
      GH_TOKEN: "${{ github.token }}",
      GH_REPO: "${{ github.repository }}",
      SHA: `\${{ steps.${prepare.id}.outputs.sha }}`,
    },
  );
  // A dry run that reused another would check nothing.
  const { id } = all[stepAt(all, [words, { ...find, if: "${{ !inputs.dry_run }}" }])];
  assert.deepEqual(jobs.prepare.outputs, {
    sha: `\${{ steps.${prepare.id}.outputs.sha }}`,
    version: `\${{ steps.${prepare.id}.outputs.version }}`,
    packages: `\${{ steps.${prepare.id}.outputs.packages }}`,
    dry_run_id: `\${{ steps.${id}.outputs.dry_run_id }}`,
    dry_run_artifacts: `\${{ steps.${id}.outputs.dry_run_artifacts }}`,
  });
  assert.equal(jobs.prepare.permissions?.actions, "read");
});

test("the jobs and artifacts have the names that release-find-dry-run.sh reads", () => {
  assert.equal(jobs["dry-run"].name, "Dry run");
  assert.equal(jobs.publish.name, "Publish");
  assert.equal(jobs["verify-install"].name, "Verify install (${{ matrix.os }})");
  for (const [job, name] of [
    ["verify-install", "npm-${{ matrix.os }}"],
    ["pack-dispatcher", "npm-dispatcher"],
  ]) {
    assert.ok(
      jobs[job].steps.some((step) => step.with?.name === name),
      `${job} has no artifact ${name}`,
    );
  }
});

test("Pack dispatcher installs the Emscripten SDK before it packs", () => {
  const action = "./.github/actions/emscripten";
  assertInOrder(stepsOf("pack-dispatcher"), [action, { uses: action }], packDispatcher);
});

test("verify-install installs Chromium before the install verification", () => {
  assertInOrder(stepsOf("verify-install"), chromium, verifyPacked);
});

test("the workflow and its actions set none of the scripts' variables for tests", () => {
  const files = [
    path.join(root, ".github", "workflows", "release.yml"),
    path.join(root, ".github", "actions", "release-tarballs", "action.yml"),
    path.join(root, ".github", "actions", "setup", "action.yml"),
    path.join(root, ".github", "actions", "emscripten", "action.yml"),
  ];
  for (const file of files) {
    // Neither the name of a step nor the script of one that only prints sets a variable, as long as
    // no other shell is set for it.
    const parsed = readYamlFile<object>(file);
    const bash = !/"shell":(?!"bash")/.test(JSON.stringify(parsed));
    const text = JSON.stringify(parsed, (_key, value) =>
      typeof (value?.run ?? value?.uses) === "string"
        ? { ...value, name: undefined, run: bash && onlyPrints(value) ? undefined : value.run }
        : value,
    );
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
