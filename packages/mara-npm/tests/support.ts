// What the tests of the release workflow's scripts (.github/scripts) share: loopback stubs of
// npm's registry and of GitHub's API, packed tarballs, temporary directories and an environment
// that reaches nothing but the stubs.

import { execFileSync, spawn } from "node:child_process";
import { type BinaryLike, createHash } from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import type { AddressInfo } from "node:net";
import os from "node:os";
import path from "node:path";
import type { TestContext } from "vitest";
import { releasePackages, root } from "../scripts/packages.mjs";

export const scripts = path.join(root, ".github", "scripts");
// A version without a prerelease part: npm 12 refuses a dry run only of such a published version.
export const version = "0.0.1";
export interface ReleasePackage {
  name: string;
  native: boolean;
  tarball: string;
}
export const packages: ReleasePackage[] = releasePackages(version);
export const natives = packages.filter((entry) => entry.native);
export const others = packages.filter((entry) => !entry.native);

export const sha1 = (buffer: BinaryLike) => createHash("sha1").update(buffer).digest("hex");
export const sha256 = (buffer: BinaryLike) => createHash("sha256").update(buffer).digest("hex");

// A new directory under TMPDIR, removed after the test.
export function temporaryDirectory(t: TestContext) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "mara-release-"));
  t.onTestFinished(() => fs.rmSync(directory, { recursive: true, force: true }));
  return directory;
}

export type Environment = NodeJS.ProcessEnv & {
  GITHUB_OUTPUT: string;
  npm_config_userconfig: string;
};

// The environment of a script: the caller's PATH and toolchain homes, a HOME, npm configuration,
// cache and Git configuration of the test's own, and none of the caller's npm, Git, GitHub, proxy
// or CI variables, so that nothing reads the maintainer's npm login or a runner's token.
export function environment(directory: string, extra: NodeJS.ProcessEnv = {}): Environment {
  const home = path.join(directory, "home");
  fs.mkdirSync(home, { recursive: true });
  const realHome = os.homedir();
  const runnerTemp = path.join(directory, "runner-temp");
  fs.mkdirSync(runnerTemp, { recursive: true });
  return {
    PATH: process.env.PATH,
    LANG: "C.UTF-8",
    TMPDIR: os.tmpdir(),
    HOME: home,
    RUSTUP_HOME: process.env.RUSTUP_HOME ?? path.join(realHome, ".rustup"),
    CARGO_HOME: process.env.CARGO_HOME ?? path.join(realHome, ".cargo"),
    XDG_CONFIG_HOME: path.join(home, ".config"),
    npm_config_userconfig: path.join(home, ".npmrc"),
    npm_config_globalconfig: path.join(home, "npmrc-global"),
    npm_config_cache: path.join(home, ".npm"),
    npm_config_update_notifier: "false",
    npm_config_audit: "false",
    npm_config_fund: "false",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_AUTHOR_NAME: "Test",
    GIT_AUTHOR_EMAIL: "test@example.invalid",
    GIT_COMMITTER_NAME: "Test",
    GIT_COMMITTER_EMAIL: "test@example.invalid",
    RUNNER_TEMP: runnerTemp,
    GITHUB_OUTPUT: path.join(directory, "github-output"),
    NPM_REGISTRY_RETRY_SECONDS: "0",
    RELEASE_POLL_SECONDS: "0",
    ...extra,
  };
}

export interface Result {
  status: number | null;
  stdout: string;
  stderr: string;
  // Standard output, then standard error.
  output: string;
}

// Runs a script of .github/scripts, or the script at an absolute path, to its end: its exit status
// and output. The script may exit before it reads its standard input: writing it then fails with
// EPIPE, which is ignored, and the result is the exit status and output. A script that cannot be
// started rejects.
export function run(
  script: string,
  args: string[],
  { cwd, env, input = "" }: { cwd: string; env: NodeJS.ProcessEnv; input?: string },
): Promise<Result> {
  return new Promise((resolve, reject) => {
    const child = spawn(path.resolve(scripts, script), args, { cwd, env });
    let stdout = "";
    let stderr = "";
    child.stdout.on("data", (chunk) => (stdout += chunk));
    child.stderr.on("data", (chunk) => (stderr += chunk));
    child.stdin.on("error", (error: NodeJS.ErrnoException) => {
      if (error.code !== "EPIPE") {
        reject(error);
      }
    });
    child.on("error", reject);
    child.on("close", (status) => resolve({ status, stdout, stderr, output: stdout + stderr }));
    child.stdin.end(input);
  });
}

// The `key=value` lines that a script wrote to GITHUB_OUTPUT.
export function outputs(env: Environment): Record<string, string> {
  if (!fs.existsSync(env.GITHUB_OUTPUT)) {
    return {};
  }
  return Object.fromEntries(
    fs
      .readFileSync(env.GITHUB_OUTPUT, "utf8")
      .split("\n")
      .filter(Boolean)
      .map((line) => [line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]),
  );
}

// Packs a package of the version with `npm pack`, with `bin/mara` printing `printed` when given,
// and returns the tarball's bytes. `salt` makes another tarball of the same name and version.
export function pack(
  directory: string,
  name: string,
  { printed, salt = "" }: { printed?: string; salt?: string } = {},
) {
  const source = fs.mkdtempSync(path.join(directory, "package-"));
  const manifest: Record<string, unknown> = {
    name,
    version,
    description: `test ${salt}`,
    license: "MIT",
  };
  if (printed !== undefined) {
    manifest.bin = { mara: "bin/mara.cjs" };
    fs.mkdirSync(path.join(source, "bin"));
    fs.writeFileSync(
      path.join(source, "bin", "mara.cjs"),
      `#!/usr/bin/env node\nconsole.log(${JSON.stringify(printed)});\n`,
      { mode: 0o755 },
    );
  }
  fs.writeFileSync(path.join(source, "package.json"), JSON.stringify(manifest));
  const output = execFileSync(
    "npm",
    ["pack", "--ignore-scripts", "--json", "--pack-destination", source],
    {
      cwd: source,
      env: environment(fs.mkdtempSync(path.join(directory, "npm-"))),
      encoding: "utf8",
    },
  );
  // npm 11 prints a list of packages, npm 12 an object keyed by the package's name.
  const [{ filename }] = Object.values<{ filename: string }>(JSON.parse(output));
  return fs.readFileSync(path.join(source, filename));
}

// A directory holding a tarball of every package of the version, named as `npm pack` names it.
export function tarballDirectory(directory: string, { printed }: { printed?: string } = {}) {
  const tarballs = path.join(directory, "tarballs");
  fs.mkdirSync(tarballs, { recursive: true });
  for (const entry of packages) {
    fs.writeFileSync(
      path.join(tarballs, entry.tarball),
      pack(directory, entry.name, entry.native ? {} : { printed }),
    );
  }
  return tarballs;
}

function readBody(request: http.IncomingMessage): Promise<Buffer> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    request.on("data", (chunk) => chunks.push(chunk));
    request.on("end", () => resolve(Buffer.concat(chunks)));
    request.on("error", reject);
  });
}

function listen(server: http.Server): Promise<number> {
  return new Promise((resolve) =>
    server.listen(0, "127.0.0.1", () => resolve((server.address() as AddressInfo).port)),
  );
}

function json(response: http.ServerResponse, status: number, value: unknown) {
  response.writeHead(status, { "content-type": "application/json" });
  response.end(typeof value === "string" ? value : JSON.stringify(value));
}

export type DistTags = Record<string, string>;

interface PackageVersion {
  version: string;
  bin?: Record<string, string>;
}

interface RegistryVersion {
  manifest: PackageVersion & { name: string };
  tarball: Buffer;
  file: string;
  shasum: string;
  integrity: string;
  hiddenReads: number;
}

interface RegistryDocument {
  versions: Record<string, RegistryVersion>;
  tags: DistTags;
  // What the next `taggedReads` reads see instead of `tags`.
  oldTags?: DistTags;
  taggedReads: number;
}

// The body of `npm publish`'s PUT.
interface Publication {
  versions: Record<string, PackageVersion>;
  "dist-tags": DistTags;
  _attachments: Record<string, { data: string }>;
}

export interface RegistryAnswer {
  status: number;
  body: unknown;
}

export type Registry = Awaited<ReturnType<typeof startRegistry>>;

// A loopback stub of npm's registry: package documents, tarballs and `npm publish`'s PUT, which
// needs the token `test-token`. Each request is logged as `METHOD name`.
export async function startRegistry(t: TestContext) {
  const documents = new Map<string, RegistryDocument>();
  const queued = new Map<string, RegistryAnswer[]>();
  const afterPublish = new Map<string, RegistryAnswer[]>();
  const log: string[] = [];
  let base: string;
  const server = http.createServer(async (request, response) => {
    const body = await readBody(request);
    const url = new URL(request.url ?? "", base);
    const tarballPath = url.pathname.match(/^\/(.+)\/-\/([^/]+\.tgz)$/);
    const name = decodeURIComponent(tarballPath ? tarballPath[1] : url.pathname.slice(1));
    log.push(`${request.method} ${name}${tarballPath ? ` ${tarballPath[2]}` : ""}`);
    const document = documents.get(name);
    if (tarballPath) {
      const entry =
        document &&
        Object.values(document.versions).find((candidate) => candidate.file === tarballPath[2]);
      if (entry === undefined) {
        return json(response, 404, { error: "Not found" });
      }
      response.writeHead(200, { "content-type": "application/octet-stream" });
      return response.end(entry.tarball);
    }
    if (request.method === "GET") {
      const answer = queued.get(name)?.shift();
      if (answer !== undefined) {
        return json(response, answer.status, answer.body);
      }
      if (document === undefined) {
        return json(response, 404, { error: "Not found" });
      }
      const versions: Record<string, unknown> = {};
      for (const [key, entry] of Object.entries(document.versions)) {
        if (entry.hiddenReads > 0) {
          entry.hiddenReads -= 1;
          continue;
        }
        versions[key] = {
          ...entry.manifest,
          dist: {
            shasum: entry.shasum,
            integrity: entry.integrity,
            tarball: `${base}/${name}/-/${entry.file}`,
          },
        };
      }
      const tags = document.taggedReads > 0 ? document.oldTags : document.tags;
      document.taggedReads = Math.max(0, document.taggedReads - 1);
      return json(response, 200, { name, "dist-tags": tags, versions });
    }
    if (request.method === "PUT") {
      if (request.headers.authorization !== "Bearer test-token") {
        return json(response, 401, { error: "unauthorized" });
      }
      const published: Publication = JSON.parse(body.toString("utf8"));
      const [key] = Object.keys(published.versions);
      if (document?.versions[key] !== undefined) {
        return json(response, 403, {
          error: "You cannot publish over the previously published versions",
        });
      }
      const [file, attachment] = Object.entries(published._attachments)[0];
      const tarball = Buffer.from(attachment.data, "base64");
      const stored = registry.add(name, published.versions[key], tarball, {
        hiddenReads: registry.hiddenReads,
      });
      stored.versions[key].file = file.replace(/^.*\//, "");
      Object.assign(stored.tags, published["dist-tags"]);
      registry.answer(name, ...(afterPublish.get(name) ?? []));
      return json(response, 200, { ok: true });
    }
    return json(response, 405, { error: "method not allowed" });
  });
  const port = await listen(server);
  base = `http://127.0.0.1:${port}`;
  t.onTestFinished(() => {
    server.close();
  });
  const registry = {
    url: base,
    log,
    // How many reads a version that `npm publish` sends stays absent, as on npm's replicas.
    hiddenReads: 0,
    // Adds a version, as published before the test, with `shasum` in place of the tarball's.
    add(
      name: string,
      manifest: PackageVersion,
      tarball: Buffer,
      { shasum, hiddenReads = 0 }: { shasum?: string; hiddenReads?: number } = {},
    ): RegistryDocument {
      const document = documents.get(name) ?? { versions: {}, tags: {}, taggedReads: 0 };
      documents.set(name, document);
      document.versions[manifest.version] = {
        manifest: {
          name,
          version: manifest.version,
          ...(manifest.bin ? { bin: manifest.bin } : {}),
        },
        tarball,
        file: `${name.replace(/^.*\//, "")}-${manifest.version}.tgz`,
        shasum: shasum ?? sha1(tarball),
        integrity: `sha512-${createHash("sha512").update(tarball).digest("base64")}`,
        hiddenReads,
      };
      return document;
    },
    // Sets a package's dist-tags; with `reads`, the next that many reads see `old` instead.
    tags(
      name: string,
      tags: DistTags,
      { old, reads = 0 }: { old?: DistTags; reads?: number } = {},
    ) {
      const document = documents.get(name) ?? { versions: {}, tags: {}, taggedReads: 0 };
      documents.set(name, document);
      document.tags = tags;
      document.oldTags = old;
      document.taggedReads = reads;
    },
    // Answers the next reads of a package with these {status, body}, in order.
    answer(name: string, ...answers: RegistryAnswer[]) {
      queued.set(name, [...(queued.get(name) ?? []), ...answers]);
    },
    // Answers the reads of a package that follow its publication with these, in order.
    answerAfterPublish(name: string, ...answers: RegistryAnswer[]) {
      afterPublish.set(name, answers);
    },
    shasum(name: string, key: string) {
      return documents.get(name)?.versions[key]?.shasum;
    },
    puts() {
      return log.filter((line) => line.startsWith("PUT ")).map((line) => line.slice(4));
    },
  };
  return registry;
}

// The npm configuration of a test that publishes to the registry stub: its token alone.
export function npmLogin(env: Environment, registry: Registry): Environment {
  const host = registry.url.replace(/^http:/, "");
  fs.writeFileSync(env.npm_config_userconfig, `${host}/:_authToken=test-token\n`);
  return { ...env, NPM_REGISTRY: registry.url };
}

interface Asset {
  id: number;
  name: string;
  state: string;
  content: Buffer;
  // Null for an asset whose digest GitHub does not give; the content's when absent.
  digest?: string | null;
}

interface Release {
  id: number;
  tag: string;
  body?: string;
  prerelease: boolean;
  assets: Asset[];
}

// A run of a workflow, as the API gives it, with its jobs and artifacts.
export interface WorkflowRun {
  id: number;
  html_url: string;
  head_sha: string;
  head_branch: string;
  event: string;
  status: string;
  conclusion: string | null;
  jobs: { name: string; conclusion: string | null }[];
  artifacts: { id: number; name: string; expired: boolean }[];
}

export type NewAsset = Omit<Asset, "id" | "state"> & { state?: string };

export type GitHub = Awaited<ReturnType<typeof startGitHub>>;

// A loopback stub of GitHub's REST API for the repository `o/r`, reached as gh reaches
// `github.localhost`: through an HTTP proxy, which is the stub, at `api.github.localhost` and
// `uploads.github.localhost`. It refuses every CONNECT, which an HTTPS request through the proxy
// would send, and logs it. Each request is logged as `METHOD path`.
export async function startGitHub(t: TestContext) {
  const releases = new Map<string, Release>();
  const runs = new Map<string, WorkflowRun[]>();
  const failures = new Map<string, RegistryAnswer>();
  const log: string[] = [];
  let nextId = 1;
  let lookups: number[] = [];
  const releaseJson = (release: Release) => ({
    id: release.id,
    tag_name: release.tag,
    name: release.tag,
    body: release.body,
    prerelease: release.prerelease,
    upload_url: `http://uploads.github.localhost/repos/o/r/releases/${release.id}/assets{?name,label}`,
    assets: release.assets.map((asset) => ({
      id: asset.id,
      name: asset.name,
      state: asset.state,
      size: asset.content.length,
      ...(asset.digest === null
        ? {}
        : { digest: asset.digest ?? `sha256:${sha256(asset.content)}` }),
      url: `http://api.github.localhost/repos/o/r/releases/assets/${asset.id}`,
      browser_download_url: `http://github.localhost/o/r/releases/download/${release.tag}/${asset.name}`,
    })),
  });
  const findAsset = (id: number) => {
    for (const release of releases.values()) {
      const asset = release.assets.find((candidate) => candidate.id === id);
      if (asset !== undefined) {
        return { release, asset };
      }
    }
    return undefined;
  };
  const server = http.createServer(async (request, response) => {
    const body = await readBody(request);
    const url = new URL(request.url ?? "", "http://api.github.localhost");
    log.push(`${request.method} ${url.host}${url.pathname}`);
    let match: RegExpMatchArray | null;
    if (request.method === "POST" && url.pathname === "/graphql") {
      return json(response, 404, { message: "Not Found" });
    }
    if ((match = url.pathname.match(/^\/repos\/o\/r\/actions\/(.+)$/))) {
      const failure = failures.get(match[1]);
      if (failure !== undefined) {
        return json(response, failure.status, failure.body);
      }
      // Every run of the workflow file, whatever the query asks for, so that a script which trusts
      // the query alone fails its test.
      const file = match[1].match(/^workflows\/([^/]+)\/runs$/)?.[1];
      if (file !== undefined) {
        const found = runs.get(file) ?? [];
        return json(response, 200, { total_count: found.length, workflow_runs: found });
      }
      const [, id, key] = match[1].match(/^runs\/(\d+)\/(jobs|artifacts)$/) ?? [];
      const found = [...runs.values()].flat().find((run) => run.id === Number(id));
      if (found !== undefined && (key === "jobs" || key === "artifacts")) {
        return json(response, 200, { total_count: found[key].length, [key]: found[key] });
      }
      return json(response, 404, { message: "Not Found" });
    }
    if ((match = url.pathname.match(/^\/repos\/o\/r\/releases\/tags\/(.+)$/))) {
      const status = lookups.shift();
      if (status !== undefined) {
        return json(response, status, { message: "stubbed" });
      }
      const release = releases.get(decodeURIComponent(match[1]));
      return release === undefined
        ? json(response, 404, { message: "Not Found" })
        : json(response, 200, releaseJson(release));
    }
    if (request.method === "POST" && url.pathname === "/repos/o/r/releases") {
      const created: { tag_name: string; prerelease?: boolean; body?: string } = JSON.parse(
        body.toString("utf8"),
      );
      const release = github.release(created.tag_name, created);
      return json(response, 201, releaseJson(release));
    }
    if ((match = url.pathname.match(/^\/repos\/o\/r\/releases\/(\d+)\/assets$/))) {
      const id = Number(match[1]);
      const release = [...releases.values()].find((candidate) => candidate.id === id);
      const name = url.searchParams.get("name");
      if (release === undefined || name === null) {
        return json(response, 404, { message: "Not Found" });
      }
      const asset = { id: nextId++, name, state: "uploaded", content: body };
      release.assets.push(asset);
      return json(response, 201, releaseJson(release).assets.at(-1));
    }
    if ((match = url.pathname.match(/^\/repos\/o\/r\/releases\/assets\/(\d+)$/))) {
      const found = findAsset(Number(match[1]));
      if (found === undefined) {
        return json(response, 404, { message: "Not Found" });
      }
      if (request.method === "DELETE") {
        found.release.assets = found.release.assets.filter((asset) => asset !== found.asset);
        response.writeHead(204);
        return response.end();
      }
      response.writeHead(200, { "content-type": "application/octet-stream" });
      return response.end(found.asset.content);
    }
    return json(response, 404, { message: "Not Found" });
  });
  server.on("connect", (request, socket) => {
    log.push(`CONNECT ${request.url}`);
    socket.end("HTTP/1.1 403 Forbidden\r\n\r\n");
  });
  const port = await listen(server);
  t.onTestFinished(() => {
    server.close();
  });
  const proxy = `http://127.0.0.1:${port}`;
  const github = {
    log,
    // The environment that sends gh and curl to the stub: the Tag job's variables, with the API at
    // `api.github.localhost`, and every proxy variable naming the stub.
    env: {
      GH_TOKEN: "test-token",
      GH_HOST: "github.localhost",
      GH_REPO: "o/r",
      GH_NO_UPDATE_NOTIFIER: "1",
      GH_PROMPT_DISABLED: "1",
      // gh sends telemetry from a detached process to https://cafe.github.com, which would reach
      // the stub as a CONNECT, after or during the test's assertions.
      GH_TELEMETRY: "false",
      GITHUB_API_URL: "http://api.github.localhost",
      http_proxy: proxy,
      HTTP_PROXY: proxy,
      https_proxy: proxy,
      HTTPS_PROXY: proxy,
    },
    // Adds a release of the tag, with assets of {name, content, state, digest}; a digest of null
    // leaves it out, as GitHub did for assets uploaded before it computed them.
    release(
      tag: string,
      {
        prerelease = false,
        assets = [],
        body,
      }: { prerelease?: boolean; assets?: NewAsset[]; body?: string } = {},
    ): Release {
      const release = {
        id: nextId++,
        tag,
        body,
        prerelease,
        assets: assets.map((asset) => ({ id: nextId++, state: "uploaded", ...asset })),
      };
      releases.set(tag, release);
      return release;
    },
    removeRelease(tag: string) {
      releases.delete(tag);
    },
    notes(tag: string) {
      return releases.get(tag)?.body;
    },
    assets(tag: string) {
      return releases.get(tag)?.assets ?? [];
    },
    // Adds a run of a workflow file.
    run(file: string, run: WorkflowRun) {
      runs.set(file, [...(runs.get(file) ?? []), run]);
    },
    // Answers every request for a path below `actions/` with this {status, body}.
    failActions(path: string, answer: RegistryAnswer) {
      failures.set(path, answer);
    },
    // Answers the next lookups of a release by tag with these statuses, in order.
    lookups(...statuses: number[]) {
      lookups = statuses;
    },
  };
  return github;
}

// Runs git in a directory with the test's environment.
export function git(cwd: string, env: NodeJS.ProcessEnv, ...args: string[]) {
  return execFileSync("git", args, { cwd, env, encoding: "utf8" }).trim();
}
