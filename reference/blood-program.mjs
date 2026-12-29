// The checks of `dev verify blood` on how scripts/blood builds the program: below a C entry a trap
// ends one request alone, and a build that fails or is stopped leaves the last program as it was.
// blood.mjs runs them and holds their markers.

import { spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { DEBUG, RELEASE, run } from "./blood-copy.mjs";

/** A trap in a call that Blood makes through C to an export of its own library ends that call alone. */
export async function checkCalls(copy) {
  const probe = copy.fresh();
  copy.edit("blood/mara/package.blood", '["mara_main"', `["mara_main", "${probe}"`);
  copy.add(
    `blood/mara/${probe}.blood`,
    `namespace mara.${probe}

@export("${probe}") pub fn step(index: u32) -> u64 {
    let answers: Vec<u64> = [7]
    answers[index.to_u64()]
}

pub shareable extern service Steps { fn step(index: u32) -> u64 = "${probe}" }

pub fn ask() needs { Steps, std.sys.Stdio } {
    std.sys.Stdio.eprintln("\${Steps.step(0)} \${Steps.step(1)} \${Steps.step(0)} \${Steps.step(1)}")
}

pub fn show(arguments: Vec<std.bytes.Bytes>) needs { std.sys.Stdio } {
    for argument in arguments {
        let line = "argument"
        for byte in argument.view_of() { line.push(" \${byte}") }
        std.sys.Stdio.eprintln(line)
    }
}

pub fn main() -> u8 needs { std.sys.Stdio } {
    let direct = step(0)
    provide { Steps } { ask() }
    direct.to_u8()
}
`,
  );
  const start = async (file) => {
    const { status, stdout, stderr } = await run(file, ["--version"], {});
    return { status, answered: stdout.startsWith("mara "), stderr: stderr.split("\n")[0] };
  };
  const entries = ["debug", "release"].map((entry) => `blood/mara/${entry}.blood`);
  const before = (code) =>
    entries.map((file) => copy.edit(file, "mara.run_program(", `${code}; mara.run_program(`));
  const undo = [
    ...entries.map((file) => copy.edit(file, "std.sys.Host", `std.sys.Host, mara.${probe}.Steps`)),
    ...before(`mara.${probe}.ask(); mara.${probe}.show(mara.split_arguments(arguments))`),
  ];
  // The last call traps, so the program must also not end with the status of an earlier trap.
  const contained = { status: 0, answered: true, stderr: "7 0 7 0" };
  // An empty argument, bytes that are no UTF-8, a line feed, and an empty one at the end.
  const script = `"$0" "" $'\\377\\376\\n' "a b" ""`;
  const passed = ["argument", "argument 255 254 10", "argument 97 32 98", "argument"];
  for (const [name, args] of Object.entries({ debug: DEBUG, release: RELEASE })) {
    const file = await copy.build(args);
    copy.row(`calls/${name}`, contained, await start(file));
    const { status, stderr } = await run("bash", ["-c", script, file], {});
    const shown = stderr.split("\n").filter((line) => line.startsWith("argument"));
    copy.row(`calls/arguments-${name}`, { status: 2, shown: passed }, { status, shown });
  }
  // The control: the same calls in an executable of Blood end it.
  const direct = ["build", `mara.${probe}.main`, "--release", "-o", "../executable"];
  const { status, stderr } = await start(await copy.build(direct));
  copy.row(
    "calls/executable-ends",
    { status: 101, trapped: true },
    { status, trapped: stderr.includes("trap: bounds_check") },
  );
  // Outside such a call a trap ends the program, with its reason.
  undo.reverse().forEach((restore) => restore());
  before(`let _ = mara.${probe}.step(1)`);
  // A standard error without a reader: the end that this shell held to open it is closed again.
  const unread = 'mkfifo "$1"; exec 4<>"$1" 3>"$1" 4<&-; rm "$1"; "$0" --version 2>&3';
  for (const [name, args] of Object.entries({ debug: DEBUG, release: RELEASE })) {
    const file = await copy.build(args);
    const ended = await start(file);
    const alone = await run("bash", ["-c", unread, file, copy.file(`unread-${name}`)], {});
    copy.row(`calls/outside-unread-${name}`, 101, alone.status);
    copy.row(
      `calls/outside-ends-${name}`,
      { status: 101, answered: false, trapped: true },
      { ...ended, stderr: undefined, trapped: ended.stderr.includes("trap: bounds_check") },
    );
  }
}

/** Whether the dynamic section of an ELF program holds packed relocations, which glibc 2.35 refuses. */
function hasPackedRelocations(file) {
  const bytes = fs.readFileSync(file);
  if (bytes.toString("latin1", 0, 6) !== "\x7fELF\x02\x01") throw new Error(`${file} is no ELF`);
  const number = (at) => Number(bytes.readBigUInt64LE(at));
  const DYNAMIC = 2;
  const RELR = 36;
  for (let index = 0; index < bytes.readUInt16LE(56); index += 1) {
    const header = number(32) + index * bytes.readUInt16LE(54);
    if (bytes.readUInt32LE(header) !== DYNAMIC) continue;
    const start = number(header + 8);
    for (let at = start; at < start + number(header + 32); at += 16)
      if (number(at) === RELR) return true;
    return false;
  }
  throw new Error(`${file} has no dynamic section`);
}

/** A build that fails or is stopped leaves the last program, and nothing else, beside it. */
export async function checkProgram(copy) {
  // OUT and the compiler are below names with spaces.
  const directory = copy.file("an out");
  const tools = path.join(copy.scratch, "the tools");
  fs.mkdirSync(tools);
  const late = path.join(directory, ".late");
  const [clang, log, hold, held] = ["clang", "log", "hold", "held"].map((name) =>
    path.join(tools, name),
  );
  // Clang behind a script, as a cross build has it. When `hold` names its step, a signal finds it at
  // work: while it compiles, it waits, and while it links, a helper of it writes beside OUT.
  fs.writeFileSync(
    clang,
    `#!/usr/bin/env bash
case " $* " in
*" mara/host.c "*) step=link ;;
*" -c "*) step=compile ;;
*) step=other ;;
esac
echo "$step" >>"${log}"
if [[ $(cat "${hold}" 2>/dev/null) == "$step" ]]; then
    echo "$$" >"${held}.new.$$" && mv "${held}.new.$$" "${held}"
    for ((i = 0; i < 500; i++)); do
        if [[ $step == link ]]; then mkdir -p "${late}"; elif [[ ! -e "${hold}" ]]; then break; fi
        sleep 0.02
    done &
    wait
fi
exec clang "$@"
`,
    { mode: 0o755 },
  );
  const args = ["program", "release", "-o", "../an out/mara"];
  const env = { BLOOD_CC: clang };
  const program = path.join(directory, "mara");
  const build = () => copy.blood(args, env);
  const version = async () => (await run(program, ["--version"], {})).stdout.split(" ")[0];
  const first = await build();
  copy.row(
    "program/spaces-and-compiler",
    { status: 0, version: "mara", files: ["mara"], steps: ["compile", "link"] },
    {
      status: first.status,
      version: await version(),
      files: fs.readdirSync(directory),
      steps: ["compile", "link"].filter((step) =>
        fs.readFileSync(log, "utf8").split("\n").includes(step),
      ),
    },
  );
  const last = fs.readFileSync(program);
  /** What a build that did not succeed must leave. */
  const LEFT = { files: ["mara"], same: true };
  const left = () => ({
    files: fs.readdirSync(directory).sort(),
    same: last.equals(fs.readFileSync(program)),
  });

  const missing = "extern int verify_missing(void);\nint main(";
  for (const [id, file, from, to, message] of [
    ["failed-compile", "blood/mara/release.blood", "mara.run_program(", "mara.absent(", "absent"],
    ["failed-c", "blood/mara/host.c", "int main(", "#error stopped\nint main(", "stopped"],
    ["failed-link", "blood/mara/host.c", "int main(", missing, "verify_missing"],
  ]) {
    const undo = [copy.edit(file, from, to)];
    if (id === "failed-link")
      undo.push(copy.edit(file, "return status;", "return status + verify_missing();"));
    const { status, stdout, stderr } = await build();
    copy.row(
      `program/${id}`,
      { failed: true, says: true, ...LEFT },
      { failed: status !== 0, says: (stdout + stderr).includes(message), ...left() },
    );
    undo.reverse().forEach((restore) => restore());
  }

  let runs = 0;
  /**
   * Starts `command`, sends it `signal` while Clang is held in `step`, and returns how it ended and
   * the process group of that Clang.
   */
  const stopped = async (step, signal, command = args) => {
    // New code each time, so that Blood compiles again.
    runs += 1;
    const code = `let _ = mara.split_arguments([${runs}]); mara.run_program(`;
    const restore = copy.edit("blood/mara/release.blood", "mara.run_program(", code);
    fs.writeFileSync(hold, step);
    fs.rmSync(held, { force: true });
    const settings = { cwd: copy.root, env: { ...copy.env, ...env }, stdio: "ignore" };
    const child = spawn(copy.file("scripts/blood"), command, settings);
    let ended;
    const gone = once(child, "exit").then(([status, by]) => (ended = status ?? by));
    for (let tries = 0; !fs.existsSync(held); tries += 1) {
      if (tries > 3000 || ended !== undefined) throw new Error(`Clang did not start to ${step}`);
      await sleep(20);
    }
    child.kill(signal);
    await gone;
    fs.rmSync(hold);
    restore();
    // A helper that still runs writes it again.
    fs.rmSync(late, { recursive: true, force: true });
    await sleep(200);
    return { ended, clang: Number(fs.readFileSync(held, "utf8")) };
  };
  for (const [step, signal] of [
    ["compile", "SIGTERM"],
    ["compile", "SIGINT"],
    ["link", "SIGTERM"],
    ["link", "SIGINT"],
    ["link", "SIGHUP"],
  ]) {
    const { ended } = await stopped(step, signal);
    copy.row(`program/${signal}-in-${step}`, { ended: 143, ...LEFT }, { ended, ...left() });
  }
  // Nothing can clean up after SIGKILL, but the next build does, and the last program stays.
  const { ended, clang: orphan } = await stopped("link", "SIGKILL");
  const kept = last.equals(fs.readFileSync(program));
  // The control: here the helper and the parts of the build are found.
  const found = fs.readdirSync(directory).map((name) => name.replace(/\d.*/, ""));
  process.kill(-orphan, "SIGKILL");
  await sleep(200);
  fs.rmSync(late, { recursive: true, force: true });
  const { status } = await build();
  copy.row(
    "program/SIGKILL",
    { ended: "SIGKILL", kept: true, found: [".late", ".program.", "mara"], status: 0, ...LEFT },
    { ended, kept, found: found.sort(), status, ...left() },
  );

  // Two builds of one program take turns.
  const both = await Promise.all([build(), build()]);
  copy.row(
    "program/two-at-once",
    { statuses: [0, 0], ...LEFT },
    { statuses: both.map((one) => one.status), ...left() },
  );

  // `build` ends as Blood does, also after a signal.
  const plain = ["build", "mara.release", "--release", "--emit", "staticlib", "-o", "../plain.a"];
  const statuses = [];
  for (const command of [plain, ["build", "mara.absent"], ["build", "--absent"]])
    statuses.push((await copy.blood(command)).status);
  const signalled = (await stopped("compile", "SIGTERM", plain)).ended;
  copy.row("program/build-statuses", [0, 1, 2, 143], [...statuses, signalled]);
}

/** The options of `scripts/blood program`, and the relocations of what it links. */
export async function checkOptions(copy) {
  // What the link would have to know too is refused, before anything is written.
  const out = ["-o", "../unwritten/mara"];
  const refused = [
    ["program"],
    ["program", "test", ...out],
    ["program", "debug"],
    ["program", "debug", "-o"],
    ["program", "debug", "extra", ...out],
    ["program", "debug", ...out, "--target"],
    ...["--emit=exe", "--lto", "--asan", "--rt-prefix", "--emit-header", "--"].map((option) => [
      "program",
      "debug",
      ...out,
      option,
    ]),
  ];
  for (const command of refused) {
    const { status, stderr } = await copy.blood(command);
    copy.row(
      `options/refuses ${command.join(" ")}`,
      { status: 2, says: true, written: false },
      {
        status,
        says: stderr.startsWith("scripts/blood: program "),
        written: fs.existsSync(copy.file("unwritten")),
      },
    );
  }
  // scripts/blood-evidence.mjs reads from it which source Blood evaluated.
  const described = await copy.blood(["program", "debug", "--json", "-o", "../described/mara"]);
  const isDocument = (text) => {
    try {
      return /^[0-9a-f]{64}$/.test(JSON.parse(text).evaluated);
    } catch {
      return false;
    }
  };
  copy.row(
    "options/--json prints only what Blood says of the library",
    { status: 0, document: true, written: true },
    {
      status: described.status,
      document: isDocument(described.stdout),
      written: fs.existsSync(copy.file("described/mara")),
    },
  );
  // The others reach Blood, and the link where it needs them.
  const machine = { x64: "x86_64", arm64: "aarch64" }[process.arch];
  const options = ["--symbols", "--opt", "1", "--target", `${machine}-unknown-linux-gnu`];
  const program = await copy.build(["program", "release", ...options, ...RELEASE.slice(2)]);
  const symbols = () => fs.readFileSync(program, "latin1").includes("\0mara_main\0");
  const { status, stdout } = await run(program, ["--version"], {});
  const named = symbols();
  await copy.build(RELEASE);
  copy.row(
    "options/passed",
    { status: 0, answered: true, named: true, without: false },
    { status, answered: stdout.startsWith("mara "), named, without: symbols() },
  );

  // The kind of the build decides on the symbols, not its entry.
  const crossed = [];
  for (const [entry, kind] of [
    ["release", "--dev"],
    ["debug", "--release"],
  ]) {
    const built = await copy.build(["program", entry, kind, "-o", "../crossed"]);
    crossed.push(fs.readFileSync(built, "latin1").includes("\0mara_main\0"));
  }
  copy.row("options/symbols-by-kind", [true, false], crossed);

  // Only a loader of glibc 2.36 or later reads packed relocations. The control asks for them.
  const programs = [await copy.build(DEBUG), await copy.build(RELEASE)];
  const packed = programs.map(hasPackedRelocations);
  copy.edit("scripts/blood", "nopack-relative-relocs", "pack-relative-relocs");
  packed.push(hasPackedRelocations(await copy.build(RELEASE)));
  copy.row("options/packed-relocations", [false, false, true], packed);
}
