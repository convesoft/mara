// A read-only npm registry for the two archives of one Verify install job. npm may ask for the other
// architecture's optional package, which is absent here and gets a 404.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import path from "node:path";
import { isDeepStrictEqual } from "node:util";
import { dispatcherName, platforms } from "./packages.mjs";

export async function startStagedRegistry(tarballs, platform, version) {
  const documents = new Map();
  const archives = new Map();
  for (const [name, file] of [
    [dispatcherName, tarballs.dispatcher],
    [platform.name, tarballs.native],
  ]) {
    const manifest = JSON.parse(execFileSync("tar", ["-xzOf", file, "package/package.json"]));
    if (manifest.name !== name || manifest.version !== version) {
      throw new Error(`expected ${name}@${version} in ${file}`);
    }
    // Only the pinned optional packages are allowed. A URL or a file dependency could bypass
    // the registry even with a private npm configuration.
    const optional =
      name === dispatcherName
        ? Object.fromEntries(platforms.map((target) => [target.name, version]))
        : undefined;
    if (
      manifest.scripts ||
      manifest.dependencies ||
      manifest.peerDependencies ||
      !isDeepStrictEqual(manifest.optionalDependencies, optional)
    ) {
      throw new Error(`unexpected scripts or dependencies in ${file}`);
    }
    const bytes = readFileSync(file);
    const route = `/${name}/-/${path.basename(file)}`;
    archives.set(route, bytes);
    const integrity = `sha512-${createHash("sha512").update(bytes).digest("base64")}`;
    documents.set(`/${name}`, { manifest, route, integrity });
  }

  const missing = new Set(archives.keys());
  const server = createServer((request, response) => {
    if (request.method !== "GET" || request.headers.authorization) {
      return response.writeHead(403).end();
    }
    const route = request.url.replace(/%2f/gi, "/");
    const entry = documents.get(route);
    if (entry) {
      const dist = { tarball: url + entry.route, integrity: entry.integrity };
      return response.writeHead(200, { "content-type": "application/json" }).end(
        JSON.stringify({
          name: entry.manifest.name,
          "dist-tags": { latest: version },
          versions: { [version]: { ...entry.manifest, dist } },
        }),
      );
    }
    if (!archives.has(route)) {
      return response.writeHead(404).end();
    }
    missing.delete(route);
    response
      .writeHead(200, { "content-type": "application/octet-stream" })
      .end(archives.get(route));
  });
  await new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });
  const url = `http://127.0.0.1:${server.address().port}`;
  return { url, missing, close: () => server[Symbol.asyncDispose]() };
}
