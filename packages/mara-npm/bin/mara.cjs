#!/usr/bin/env node
// The dispatcher of `@convesoft/mara` (DES-PACKAGES): it runs the `mara` of the native package of
// this platform, installed at exactly this package's version.

"use strict";

const fs = require("node:fs");
const path = require("node:path");

const minimumNode = "26.1.0";
const minimumGlibc = "2.35";

// One row per platform that has a native package. The packaging script reads this table for the
// dispatcher's optional dependencies and for each native package's `os`, `cpu` and `libc`.
const platforms = [
  {
    os: "linux",
    cpu: "x64",
    libc: "glibc",
    name: "@convesoft/mara-linux-x64-gnu",
    label: `Linux x64 with glibc ${minimumGlibc} or later`,
  },
  {
    os: "linux",
    cpu: "arm64",
    libc: "glibc",
    name: "@convesoft/mara-linux-arm64-gnu",
    label: `Linux arm64 with glibc ${minimumGlibc} or later`,
  },
];

function supported() {
  return `Supported platforms: ${platforms.map((platform) => platform.label).join("; ")}.`;
}

function fail(message) {
  process.stderr.write(`mara: ${message}\n`);
  process.exitCode = 1;
}

// Compares two dotted version strings, such as glibc's `2.35`, part by part as numbers.
function compareVersions(left, right) {
  const a = left.split(".").map(Number);
  const b = right.split(".").map(Number);
  for (let index = 0; index < Math.max(a.length, b.length); index += 1) {
    const difference = (a[index] ?? 0) - (b[index] ?? 0);
    if (difference !== 0) {
      return difference;
    }
  }
  return 0;
}

// The folder of the native package for this platform, installed for this dispatcher at its
// version; throws an error whose message says why none can run. The Node library loads its addon
// from the same folder (DES-NODE-LIBRARY).
function nativePackage() {
  const platform = platforms.find(
    (candidate) => candidate.os === process.platform && candidate.cpu === process.arch,
  );
  if (platform === undefined) {
    throw new Error(
      `Mara has no native package for ${process.platform} ${process.arch}. ${supported()}`,
    );
  }

  if (platform.libc === "glibc") {
    const found = process.report.getReport().header.glibcVersionRuntime;
    if (typeof found !== "string") {
      throw new Error(
        `Mara requires glibc ${minimumGlibc} or later, and Node reports no glibc on this system, ` +
          `as on musl. ${supported()}`,
      );
    }
    if (!/^\d+(\.\d+)*$/.test(found) || compareVersions(found, minimumGlibc) < 0) {
      throw new Error(
        `Mara requires glibc ${minimumGlibc} or later; this system has glibc ${found}.`,
      );
    }
  }

  const version = JSON.parse(
    fs.readFileSync(path.join(__dirname, "..", "package.json"), "utf8"),
  ).version;
  const reinstall =
    `Reinstall @convesoft/mara@${version} with optional dependencies enabled ` +
    "(without --omit=optional or --no-optional).";
  const directory = installedPackage(platform.name);
  if (directory === undefined) {
    throw new Error(
      `The native package ${platform.name}@${version} is not installed. ${reinstall}`,
    );
  }
  const installed = JSON.parse(
    fs.readFileSync(path.join(directory, "package.json"), "utf8"),
  ).version;
  if (installed !== version) {
    throw new Error(
      `The native package ${platform.name} at ${directory} has version ${installed}, and ` +
        `@convesoft/mara ${version} needs exactly ${version}. ${reinstall}`,
    );
  }
  return directory;
}

// The folder of the package `name` installed for this dispatcher, links resolved: the first
// `node_modules` folder on the dispatcher's own ancestor path that holds it, in the order of
// Node's resolution, as npm, pnpm and npx install it. Node's global folders and `NODE_PATH` are
// left out, so a package found only there counts as not installed.
function installedPackage(name) {
  const ancestors = new Set();
  for (let folder = __dirname; ; folder = path.dirname(folder)) {
    ancestors.add(path.join(folder, "node_modules"));
    if (path.dirname(folder) === folder) {
      break;
    }
  }
  for (const folder of require.resolve.paths(name) ?? []) {
    if (ancestors.has(folder) && fs.existsSync(path.join(folder, name, "package.json"))) {
      return fs.realpathSync(path.join(folder, name));
    }
  }
  return undefined;
}

if (require.main === module) {
  let binary;
  try {
    // Older Node versions can abort on a failed execve even when npm only warned about engines.
    if (compareVersions(process.versions.node, minimumNode) < 0) {
      throw new Error(
        `Mara requires Node ${minimumNode} or later; found ${process.versions.node}.`,
      );
    }
    binary = path.join(nativePackage(), "bin", "mara");
    process.execve(binary, [binary, ...process.argv.slice(2)], process.env);
  } catch (error) {
    fail(binary === undefined ? error.message : `could not start ${binary}: ${error.message}`);
  }
} else {
  module.exports = { minimumNode, minimumGlibc, platforms, nativePackage };
}
