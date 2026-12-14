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

/** Match the workspace's postMessage before JSON can call a caller's toJSON method. */
export function cloneArgs(args, stats) {
  try {
    return structuredClone(args);
  } catch (error) {
    throw invalidArgument(`the call cannot be sent: ${error?.message ?? error}`, stats);
  }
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
