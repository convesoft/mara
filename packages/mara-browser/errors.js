/** A failed request, with the failure object that `--format json` prints. */
export class MaraError extends Error {
  constructor(reply, stats) {
    super(reply.error.message);
    this.name = "MaraError";
    this.code = reply.error.code;
    this.diagnostics = reply.error.diagnostics;
    this.reply = reply;
    if (stats !== undefined) {
      this.stats = stats;
    }
  }
}

/** The work of a call that ran nothing, as its stats line would hold it. */
export const NO_WORK = {
  format_version: 1,
  file_reads: 0,
  hashes: 0,
  parses: 0,
  snapshot_builds: 0,
  code_scans: 0,
  subprocess_spawns: 0,
  check_steps: 0,
  program_runs: 0,
};

/** The result of `answer`, whose `text` is the printed JSON, with `work` when `stats` is asked for. */
export function unwrap(answer, work, stats) {
  const reply = JSON.parse(answer.text);
  if (answer.failed) {
    throw new MaraError(reply, stats ? work : undefined);
  }
  return stats ? { result: reply, stats: work } : reply;
}

/** The response that holds the WebAssembly module of `name` at `url`. */
export async function fetchModule(name, url) {
  let response;
  try {
    response = await fetch(url);
  } catch (error) {
    throw new Error(`cannot load ${name}'s WebAssembly module ${url}: ${error.message}`);
  }
  if (!response.ok) {
    throw new Error(
      `cannot load ${name}'s WebAssembly module ${url}: HTTP status ${response.status}`,
    );
  }
  return response;
}

/** A refusal before the operation ran. */
export function failure(code, message, stats) {
  const reply = { format_version: 1, error: { code, message, diagnostics: [] } };
  return new MaraError(reply, stats ? { ...NO_WORK } : undefined);
}

export function invalidArgument(message, stats) {
  return failure("invalid-argument", message, stats);
}

export function checkName(name, stats) {
  if (typeof name !== "string") {
    throw invalidArgument("`name` is no string", stats);
  }
}

function scalarObject(value) {
  return (
    value instanceof String ||
    value instanceof Number ||
    value instanceof Boolean ||
    value instanceof BigInt ||
    value instanceof Date
  );
}

/** Check cloned arguments before enumeration drops a boxed value or JSON turns a Date into text or null. */
export function checkArgs(args, stats) {
  if (scalarObject(args)) {
    throw invalidArgument("the arguments must be an object of named parameters", stats);
  }
  if (scalarObject(args?.input)) {
    throw invalidArgument("`input` must be an object of named inputs", stats);
  }
  for (const [name, value] of Object.entries(args ?? {})) {
    const repeated =
      Array.isArray(value) && Array.prototype.some.call(value, (entry) => entry instanceof Date);
    if (value instanceof Date || repeated) {
      throw invalidArgument(`\`${name}\` cannot contain a Date`, stats);
    }
  }
  for (const [name, value] of Object.entries(args?.input ?? {})) {
    if (value instanceof Date) {
      throw invalidArgument(`input \`${name}\` must be a string or a list of rows`, stats);
    }
  }
}

/** Match the workspace's postMessage before JSON can call a caller's toJSON method. */
export function cloneArgs(args, stats) {
  let cloned;
  try {
    cloned = structuredClone(args);
  } catch (error) {
    throw invalidArgument(`the call cannot be sent: ${error?.message ?? error}`, stats);
  }
  checkArgs(cloned, stats);
  return cloned;
}

export function stringify(value, stats) {
  try {
    return JSON.stringify(value, (key, member) => {
      if (typeof member === "function" || typeof member === "symbol") {
        throw new TypeError(`cannot serialize a ${typeof member}`);
      }
      if (member instanceof Number) {
        throw new TypeError(`\`${key}\` must be a primitive number`);
      }
      if (typeof member === "number" && !Number.isFinite(member)) {
        throw new TypeError(`\`${key}\` must be a finite number`);
      }
      if (member instanceof String) {
        throw new TypeError(`\`${key}\` must be a primitive string`);
      }
      if (!key.isWellFormed() || (typeof member === "string" && !member.isWellFormed())) {
        throw new TypeError("an argument contains an unpaired UTF-16 surrogate");
      }
      return member;
    });
  } catch (error) {
    throw invalidArgument(`the arguments are no JSON: ${error?.message ?? error}`, stats);
  }
}
