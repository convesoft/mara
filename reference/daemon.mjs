// Checks the daemon of the Blood port as processes: blood/fixture serves test operations through
// blood/mara/daemon, built as Mara will be, from disposable copies of the sources.
//
//   dev exec node reference/daemon.mjs
//
// The tests in blood/ prove the parts. This proves what only processes show: starts, restarts, stops,
// lost daemons, idle exit, and that no failure leaves a process, descriptor or directory behind. It runs
// every case on a debug and on a release build. A third build has faults, and the cases that name one
// must fail on it. Prints one JSON array with a row {id, expected, actual} for each and exits as
// `dev verify cli` does. Linux only.

import { execFile } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { copyWorkspace } from "./blood-workspace.mjs";
import { checkout } from "./support.mjs";

const SERVER = "blood/mara/daemon/server.blood";
/** Faults in the sources, each with the case that must find it. */
const FAULTS = [
  ["another daemon's socket stays", SERVER, "&& identity(runtime.socket) == socket {", "{"],
  [
    "a running request sends heartbeats",
    SERVER,
    "if beating { beating = send(fd, heartbeat(d.pid)) }",
    "if !beating { beating = send(fd, heartbeat(d.pid)) }",
  ],
  [
    "a stop ends evaluations and waits for writes",
    SERVER,
    "mut s => s.is_busy() })",
    "mut s => s.is_busy() && !s.stopping })",
  ],
  [
    "failed requests leave nothing behind",
    SERVER,
    "    std.os.close_quiet(move fd)\n    Daemon.release(move daemon)",
    "    let _ = std.os.into_raw(move fd)\n    Daemon.release(move daemon)",
  ],
];

function run(file, args, options = {}) {
  return new Promise((resolve, reject) => {
    const child = execFile(
      file,
      args,
      { timeout: 240_000, maxBuffer: 2 ** 28, ...options },
      (error, stdout, stderr) => {
        if (error && typeof error.code !== "number")
          reject(new Error(`${file} ${args.join(" ")}: ${error.message}${stderr}`));
        else resolve({ status: error?.code ?? 0, stdout, stderr });
      },
    );
    child.stdin.end();
  });
}

/** Builds the fixture in `root`, a copy of the sources, and returns the program. */
async function build(root, mode) {
  const env = { ...process.env, XDG_CACHE_HOME: path.join(root, "cache") };
  env.BLOOD_PKG_CACHE ??= path.join(
    process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"),
    "blood/v1/pkgs",
  );
  const out = path.join(root, `out${mode}`);
  fs.mkdirSync(out);
  const step = async (file, args) => {
    const { status, stdout, stderr } = await run(file, args, { cwd: root, env });
    if (status !== 0) throw new Error(`${file} ${args.join(" ")}: ${stdout}${stderr}`);
  };
  const library = path.join(out, "fixture.a");
  await step(path.join(root, "scripts/blood"), [
    "build",
    "fixture",
    mode,
    "--emit",
    "staticlib",
    "--emit-header",
    path.join(out, "fixture.h"),
    "-o",
    library,
  ]);
  const program = path.join(out, "fixture");
  await step(process.env.BLOOD_CC || "clang", [
    "-O1",
    `-I${out}`,
    path.join(root, "blood/fixture/host.c"),
    library,
    "-lm",
    "-ldl",
    "-lpthread",
    "-o",
    program,
  ]);
  return program;
}

function copy(scratch, name) {
  const root = path.join(scratch, name);
  copyWorkspace(checkout, root);
  return root;
}

/**
 * Whether a process still runs. One that exits closes its connections a moment before it is a zombie,
 * and runs nothing more by then: `PF_EXITING` tells it.
 */
const alive = (pid) => {
  try {
    const [state, , , , , , flags] = fs
      .readFileSync(`/proc/${pid}/stat`, "utf8")
      .split(") ")
      .at(-1)
      .split(" ");
    return state !== "Z" && state !== "X" && (Number(flags) & 4) === 0;
  } catch {
    return false;
  }
};

async function until(test, milliseconds = 10_000) {
  for (const end = Date.now() + milliseconds; Date.now() < end; await sleep(10))
    if (await test()) return true;
  return false;
}

const frame = (value) => {
  const payload = Buffer.isBuffer(value) ? value : Buffer.from(JSON.stringify(value));
  const head = Buffer.alloc(4);
  head.writeUInt32BE(payload.length);
  return Buffer.concat([head, payload]);
};

/** Frames of a socket, read in order: null at its end. */
class Peer {
  constructor(socket) {
    this.socket = socket;
    this.data = Buffer.alloc(0);
    this.ended = false;
    socket.on("data", (part) => (this.data = Buffer.concat([this.data, part])));
    socket.on("error", () => (this.ended = true));
    socket.on("close", () => (this.ended = true));
    socket.on("end", () => (this.ended = true));
  }

  async read(milliseconds = 10_000) {
    const whole = () => this.data.length >= 4 && this.data.length >= 4 + this.data.readUInt32BE();
    if (!(await until(() => whole() || this.ended, milliseconds)))
      throw new Error("no frame in time");
    if (!whole()) return null;
    const end = 4 + this.data.readUInt32BE();
    const value = JSON.parse(this.data.subarray(4, end));
    this.data = this.data.subarray(end);
    return value;
  }

  /** The next frame that is no heartbeat, and how many came before it. */
  async answer() {
    for (let beats = 0; ; beats += 1) {
      const value = await this.read();
      if (value?.working !== true) return { value, beats };
    }
  }

  async ask(value) {
    this.socket.write(frame(value));
    return (await this.answer()).value;
  }
}

/** Directories of one case, and the processes that it started. */
class Box {
  constructor(program) {
    this.program = program;
    // Short, since a socket's path has at most 107 bytes.
    this.root = fs.mkdtempSync(path.join(process.env.XDG_RUNTIME_DIR || os.tmpdir(), "md."));
    for (const name of ["r", "t", "p"]) fs.mkdirSync(path.join(this.root, name), { mode: 0o700 });
    this.runtime = path.join(this.root, "r");
    this.temp = path.join(this.root, "t");
    this.project = path.join(this.root, "p");
    this.env = {
      PATH: process.env.PATH,
      HOME: this.root,
      TMPDIR: this.temp,
      XDG_RUNTIME_DIR: this.runtime,
    };
    this.peers = [];
  }

  options(env = {}) {
    return { cwd: this.project, env: { ...this.env, ...env } };
  }

  run(args, env) {
    return run(this.program, args, this.options(env));
  }

  /** Runs a shell script, where `$1` is the program, for what Node cannot express: bytes and limits. */
  sh(script, env) {
    return run("sh", ["-c", script, "sh", this.program], this.options(env));
  }

  async text(...args) {
    const { stdout, stderr } = await this.run(args);
    return (stdout + stderr).trim();
  }

  async start(env) {
    const { stdout, stderr } = await this.run(["start"], env);
    const [, pid] = /^(?:started|running) (\d+)$/m.exec(stdout) ?? [];
    if (!pid) throw new Error(`no start: ${stdout}${stderr}`);
    return Number(pid);
  }

  async served() {
    return Number((await this.text("status")).split(" ")[1]);
  }

  get mara() {
    return path.join(this.runtime, "mara");
  }

  names() {
    return fs.existsSync(this.mara)
      ? fs
          .readdirSync(this.mara)
          .map((name) => path.extname(name))
          .sort()
      : [];
  }

  socket(extension = ".sock") {
    return path.join(
      this.mara,
      fs
        .readdirSync(this.mara)
        .find((name) => name.endsWith(".lock"))
        .replace(".lock", extension),
    );
  }

  async connect() {
    const socket = net.connect(this.socket());
    const peer = new Peer(socket);
    this.peers.push(socket);
    await once(socket, "connect");
    return peer;
  }

  /** The processes that carry this case's directories, whoever started them. */
  processes() {
    const mark = Buffer.from(this.root);
    return fs
      .readdirSync("/proc")
      .filter((name) => {
        if (!/^\d+$/.test(name)) return false;
        try {
          return fs.readFileSync(`/proc/${name}/environ`).includes(mark) && alive(name);
        } catch {
          return false;
        }
      })
      .map(Number);
  }

  /** Takes the daemon's place: `serve` gets each connection. */
  async stand(serve) {
    await this.start();
    await this.text("stop");
    const server = net.createServer((socket) => {
      this.peers.push(socket);
      serve(new Peer(socket));
    });
    server.listen(this.socket());
    await once(server, "listening");
    fs.chmodSync(this.socket(), 0o600);
    this.server = server;
  }

  /** The build's key, as the program sends it. */
  async key() {
    const box = new Box(this.program);
    try {
      let key;
      await box.stand(async (peer) => {
        key = (await peer.read()).build;
        peer.socket.end(frame({ version: 1, pid: 1, error: "x", message: "x" }));
      });
      await box.text("status");
      return key;
    } finally {
      await box.end();
    }
  }

  async end() {
    for (const socket of this.peers) socket.destroy();
    this.server?.close();
    const left = this.processes();
    for (const pid of left) process.kill(pid, "SIGKILL");
    await until(() => this.processes().length === 0);
    fs.rmSync(this.root, { recursive: true, force: true });
  }
}

const operation = (box, key, word, argument, more = {}) => ({
  version: 1,
  build: key,
  request: "operation",
  words: [word],
  arguments: [argument],
  options: [],
  supplied: [],
  project: null,
  cwd: box.project,
  umask: 0o022,
  temp_dir: box.temp,
  json: false,
  ...more,
});

/** Descriptors, threads and children of a process. A thread may end meanwhile, and has no children then. */
const held = (pid) => {
  const tasks = fs.readdirSync(`/proc/${pid}/task`);
  const children = (task) => {
    try {
      return fs
        .readFileSync(`/proc/${pid}/task/${task}/children`, "utf8")
        .split(" ")
        .filter(Boolean);
    } catch {
      return [];
    }
  };
  return {
    descriptors: fs.readdirSync(`/proc/${pid}/fd`).length,
    threads: tasks.length,
    children: tasks.flatMap(children).length,
  };
};

/** Each case returns [expected, actual]. */
const CASES = {
  "a direct first call adds no work": async (box) => {
    const flag = await box.text("--no-daemon", "show", "x");
    const ci = (await box.run(["show", "x"], { CI: "1" })).stdout.startsWith("direct: x");
    const off = (await box.run(["show", "x"], { MARA_NO_DAEMON: "1" })).stdout.startsWith(
      "direct: x",
    );
    await sleep(300);
    return [
      [true, true, true, [], []],
      [flag.startsWith("direct: x"), ci, off, box.names(), box.processes()],
    ];
  },

  "a first call runs in its process and starts one daemon for the next": async (box) => {
    const shown = (await box.sh('umask 027; "$1" show "a b"')).stdout.trim();
    const served = await until(async () => (await box.text("status")) !== "none");
    const next = (await box.sh('umask 027; "$1" show "a b"')).stdout.trim();
    const expected = `a b in ${box.project} umask ${0o027} temp ${box.temp}`;
    // The launcher that the client left has exited.
    await until(() => box.processes().length === 1);
    return [
      [`direct: ${expected}`, true, `daemon: ${expected}`, 1, 1],
      [shown, served, next, box.processes().length, await box.served()],
    ];
  },

  "what a daemon creates has the modes of a direct call": async (box) => {
    const modes = (name) =>
      ["", "directory", "file", "private"].map((entry) =>
        (fs.statSync(path.join(box.project, name, entry)).mode & 0o7777).toString(8),
      );
    const actual = [];
    for (const umask of ["000", "027", "077"]) {
      const direct = (
        await box.sh(`umask ${umask}; "$1" --no-daemon make direct${umask}`)
      ).stdout.trim();
      // Under another umask than its callers'.
      await box.sh('umask 022; "$1" start');
      const served = (await box.sh(`umask ${umask}; "$1" make served${umask}`)).stdout.trim();
      actual.push([direct, served, modes(`direct${umask}`), modes(`served${umask}`)]);
    }
    const expected = [
      ["777", "777", "666", "600"],
      ["750", "750", "640", "600"],
      ["700", "700", "600", "600"],
    ];
    return [expected.map((modes) => ["direct: make", "daemon: make", modes, modes]), actual];
  },

  "a start refuses an origin that no browser sends": async (box) => {
    const refused = await box.run(["start", "http://a/"]);
    const names = box.names();
    return [
      [1, true, [], true],
      [
        refused.status,
        refused.stderr.includes("is no origin as a browser sends it"),
        names,
        (await box.text("start", "http://a")).startsWith("started "),
      ],
    ];
  },

  "a client that lives on reaps its launcher once the daemon serves": async (box) => {
    const first = await box.text("--wait", "show", "x");
    const next = await box.text("show", "x");
    return [
      ["direct: x", "launcher reaped", true, 1],
      [
        first.slice(0, 9),
        first.split("\n")[1],
        next.startsWith("daemon: x"),
        box.processes().length,
      ],
    ];
  },

  "starts at once give one daemon": async (box) => {
    const outputs = await Promise.all(Array.from({ length: 20 }, () => box.text("start")));
    const pids = new Set(outputs.map((line) => line.split(" ")[1]));
    return [
      [1, 1, 1, [".lock", ".sock"]],
      [
        outputs.filter((line) => line.startsWith("started")).length,
        pids.size,
        box.processes().length,
        box.names(),
      ],
    ];
  },

  "a daemon starts over the socket of one that was killed": async (box) => {
    const actual = [];
    for (let round = 0; round < 3; round += 1) {
      const pid = await box.start();
      process.kill(pid, "SIGKILL");
      await until(() => !alive(pid));
      const stale = box.names();
      const none = await box.text("status");
      const next = await box.start();
      actual.push([stale, none, next !== pid, await box.text("stop"), alive(next), box.names()]);
      const expected = [[".lock", ".sock"], "none", true, `stopped ${next}`, false, [".lock"]];
      if (JSON.stringify(actual.at(-1)) !== JSON.stringify(expected))
        return [expected, actual.at(-1)];
    }
    return [3, actual.length];
  },

  "each signal stops the daemon and removes its socket": async (box) => {
    const actual = [];
    for (const signal of ["SIGTERM", "SIGINT", "SIGHUP"]) {
      const pid = await box.start();
      process.kill(pid, signal);
      actual.push(await until(() => !alive(pid)), box.names());
    }
    return [[true, [".lock"], true, [".lock"], true, [".lock"]], actual];
  },

  "another daemon's socket stays": async (box) => {
    const pid = await box.start();
    fs.unlinkSync(box.socket());
    const server = net.createServer().listen(box.socket());
    await once(server, "listening");
    process.kill(pid, "SIGTERM");
    const ended = await until(() => !alive(pid));
    const names = box.names();
    server.close();
    return [
      [true, [".lock", ".sock"]],
      [ended, names],
    ];
  },

  "the daemon leaves its caller and keeps private files": async (box) => {
    const pid = Number((await box.sh('umask 000; "$1" start')).stdout.trim().split(" ")[1]);
    const mode = (file) => (fs.statSync(file).mode & 0o7777).toString(8);
    const stat = fs.readFileSync(`/proc/${pid}/stat`, "utf8").split(") ")[1].split(" ");
    const streams = [0, 1, 2].map((fd) => fs.readlinkSync(`/proc/${pid}/fd/${fd}`));
    return [
      ["700", "600", "600", "/", String(pid), "/dev/null,/dev/null,/dev/null", String(pid)],
      [
        mode(box.mara),
        mode(box.socket()),
        mode(box.socket(".lock")),
        fs.readlinkSync(`/proc/${pid}/cwd`),
        stat[3],
        String(streams),
        fs.readFileSync(box.socket(".lock"), "utf8"),
      ],
    ];
  },

  "bad frames end or refuse one request alone": async (box) => {
    const key = await box.key();
    const pid = await box.start();
    const peer = await box.connect();
    const codes = [];
    for (const value of [
      Buffer.from("{"),
      Buffer.from([0xff]),
      Buffer.alloc(0),
      {},
      [],
      { version: 2, build: key, request: "status" },
      { version: 1, build: "x", request: "status" },
      { version: 1, build: key, request: "x" },
      operation(box, key, "none", "x"),
      operation(box, key, "show", "x", { arguments: [] }),
      operation(box, key, "show", "x", { umask: 512 }),
    ])
      codes.push((await peer.ask(value)).error);
    // The same connection still serves.
    codes.push((await peer.ask(operation(box, key, "show", "x"))).text.startsWith("x in "));
    for (const bytes of [
      Buffer.from([0xff, 0xff, 0xff, 0xff]),
      Buffer.from([0, 0]),
      Buffer.from([0, 0, 0, 9, 1]),
    ]) {
      const cut = await box.connect();
      cut.socket.end(bytes);
      codes.push(await cut.read());
    }
    codes.push(
      (await box.text("status")).startsWith(`${pid} 1 `) ||
        (await box.text("status")) === `${pid} 1`,
    );
    const malformed = "malformed-request";
    return [
      [
        malformed,
        malformed,
        malformed,
        malformed,
        malformed,
        malformed,
        "other-build",
        "unknown-request",
        malformed,
        malformed,
        malformed,
        true,
        null,
        null,
        null,
        true,
      ],
      codes,
    ];
  },

  "a running request sends heartbeats": async (box) => {
    const key = await box.key();
    const pid = await box.start();
    const slow = await box.connect();
    slow.socket.write(frame(operation(box, key, "sleep", "2500")));
    // Other clients are served meanwhile.
    const from = Date.now();
    const others = await Promise.all(Array.from({ length: 8 }, () => box.text("show", "y")));
    const quick = Date.now() - from < 2000;
    const { value, beats } = await slow.answer();
    return [
      [8, true, 2, "sleep", pid],
      [
        others.filter((line) => line.startsWith("daemon: y")).length,
        quick,
        beats,
        value?.text,
        value?.pid,
      ],
    ];
  },

  "a trap loses its own request alone": async (box) => {
    const pid = await box.start();
    const running = box.text("sleep", "1500");
    const actual = [];
    for (const word of ["trap-head", "trap-prepare", "trap-run"]) {
      const { status, stderr } = await box.run([word, "x"]);
      actual.push([
        status,
        stderr.includes(
          `daemon-lost: the daemon (process ${pid}) gave no answer to \`${word}\`: it closed the connection before it answered.`,
        ),
      ]);
      actual.push((await box.text("show", "z")).startsWith("daemon: z"));
    }
    actual.push(await running, await box.served());
    return [[[1, true], true, [1, true], true, [1, true], true, "daemon: sleep", 4], actual];
  },

  "failed requests leave nothing behind": async (box) => {
    const key = await box.key();
    const pid = await box.start();
    await box.text("show", "warm");
    // The next connection joins the threads that ended.
    const settled = async () => {
      await box.text("status");
      return held(pid);
    };
    const before = await settled();
    const fail = async (index) => {
      const peer = await box.connect();
      const word = ["trap-head", "trap-prepare", "trap-run"][index % 3];
      if (index % 4 === 3) peer.socket.end(Buffer.from([0, 0, 1, 0, 1]));
      else peer.socket.write(frame(operation(box, key, word, "x")));
      const answer = await peer.read();
      peer.socket.destroy();
      return answer;
    };
    const answers = await Promise.all(Array.from({ length: 40 }, (_, index) => fail(index)));
    const same = await until(
      async () => JSON.stringify(await settled()) === JSON.stringify(before),
    );
    const good = (await box.text("show", "x")).startsWith("daemon: x");
    return [
      [0, true, true, before],
      [answers.filter((answer) => answer !== null).length, same, good, await settled()],
    ];
  },

  "a daemon without descriptors recovers": async (box) => {
    const pid = Number((await box.sh('ulimit -n 24; "$1" start')).stdout.trim().split(" ")[1]);
    const before = held(pid).descriptors;
    const peers = await Promise.all(Array.from({ length: 40 }, () => box.connect()));
    const full = await until(() => held(pid).descriptors >= 23);
    for (const peer of peers) peer.socket.destroy();
    const freed = await until(() => held(pid).descriptors === before);
    return [
      [true, true, true],
      [full, freed, (await box.text("show", "x")).startsWith("daemon: x")],
    ];
  },

  "a start that fails leaves no daemon, and the next one starts": async (box) => {
    const { status, stderr } = await box.run(["start"], { RUST_MIN_STACK: String(2n ** 62n) });
    const left = [box.names(), box.processes()];
    fs.mkdirSync(box.socket());
    const blocked = await box.run(["start"]);
    fs.rmdirSync(box.socket());
    await box.start();
    return [
      [1, true, [[".lock"], []], true, true],
      [
        status,
        stderr.includes("the daemon could not start: cannot start a thread: "),
        left,
        blocked.stderr.includes("is no socket; remove it"),
        (await box.text("show", "x")).startsWith("daemon: x"),
      ],
    ];
  },

  "a daemon that is killed gives daemon-lost": async (box) => {
    const pid = await box.start();
    const lost = box.run(["sleep", "20000"]);
    await until(async () => held(pid).threads > 4 || (await sleep(20)));
    process.kill(pid, "SIGKILL");
    const { status, stderr } = await lost;
    return [
      [1, true],
      [
        status,
        stderr.includes(
          `daemon-lost: the daemon (process ${pid}) gave no answer to \`sleep\`: it closed the connection`,
        ),
      ],
    ];
  },

  "a daemon that hangs gives daemon-lost after 15 s": async (box) => {
    const pid = await box.start();
    process.kill(pid, "SIGSTOP");
    const from = Date.now();
    const { stderr } = await box.run(["show", "x"]);
    const seconds = Math.floor((Date.now() - from) / 1000);
    process.kill(pid, "SIGCONT");
    return [
      [true, true],
      [
        stderr.includes("it sent nothing for 15 s, so it has stopped or hangs"),
        seconds >= 15 && seconds <= 17,
      ],
    ];
  },

  "a dispatched request never runs again": async (box) => {
    const seen = [];
    let reply = null;
    await box.stand(async (peer) => {
      seen.push((await peer.read())?.words?.[0]);
      if (reply === null) peer.socket.destroy();
      else peer.socket.end(frame(reply));
    });
    const outputs = [];
    for (reply of [null, Buffer.from("x"), { pid: 5 }])
      outputs.push((await box.run(["write", "f"])).stderr);
    const absent = !fs.existsSync(path.join(box.project, "f"));
    // A refusal ran nothing, so the client runs the request itself.
    reply = { version: 1, pid: 5, error: "stopping", message: "" };
    const refused = await box.text("write", "f");
    return [
      [true, true, true, true, "direct: write", "written", 4],
      [
        /closed the connection before|could not be read/.test(outputs[0]),
        outputs[1].includes("its answer is not JSON: "),
        outputs[2].includes("(process 5)") && outputs[2].includes("its answer holds no reply"),
        absent,
        refused,
        fs.readFileSync(path.join(box.project, "f"), "utf8"),
        seen.length,
      ],
    ];
  },

  "a stop ends evaluations and waits for writes": async (box) => {
    const pid = await box.start();
    const requests = [
      box.run(["evaluate", "x"]),
      box.run(["sleep", "20000"]),
      box.run(["write", "f"]),
    ];
    await until(() => fs.readdirSync(box.temp).length === 1 && held(pid).threads >= 9);
    const stopped = await box.text("stop");
    const atStop = [alive(pid), fs.readdirSync(box.temp), box.names()];
    const [evaluation, read, write] = await Promise.all(requests);
    return [
      [`stopped ${pid}`, [false, [], [".lock"]], true, true, "daemon: write", "written"],
      [
        stopped,
        atStop,
        evaluation.stderr.includes("daemon-lost"),
        read.stderr.includes("daemon-lost"),
        write.stdout.trim(),
        fs.readFileSync(path.join(box.project, "f"), "utf8"),
      ],
    ];
  },

  "a file has its client's mode": async (box) => {
    await box.start();
    await box.sh('umask 007; "$1" write f');
    return [
      ["660", 1],
      [(fs.statSync(path.join(box.project, "f")).mode & 0o777).toString(8), await box.served()],
    ];
  },

  "an idle daemon exits, whatever asks for its status": async (box) => {
    const from = Date.now();
    const pid = await box.start({ MARA_TEST_IDLE_SECONDS: "1" });
    while (alive(pid) && Date.now() - from < 10_000) await box.text("status");
    const unused = Date.now() - from;
    const names = box.names();
    const next = await box.start({ MARA_TEST_IDLE_SECONDS: "1" });
    // A request that runs longer keeps it, and its end begins the period.
    const long = await box.text("--project", "q", "sleep", "2000");
    const sessions = await box.text("status");
    const ended = Date.now();
    await until(() => !alive(next));
    const idle = Date.now() - ended;
    return [
      [true, [".lock"], "daemon: sleep", `${next} 1 ${box.project}/q`, true],
      [unused >= 1000 && unused < 4000, names, long, sessions, idle >= 500 && idle < 4000],
    ];
  },

  "names that are no UTF-8 work": async (box) => {
    // A runtime directory and a program with such names, and an environment that the daemon inherits.
    const script = `
      b=$(printf 'b\\377'); mkdir -m 700 "../$b"; cp "$1" "../$b/program"; p="$PWD/../$b/program"
      export XDG_RUNTIME_DIR="$PWD/../$b" MARK="$b"
      "$p" show 1
      n=0; while [ "$("$p" status)" = none ] && [ $n -lt 500 ]; do n=$((n + 1)); sleep 0.02; done
      "$p" show 2
      # A directory cannot travel as JSON text, so the request stays in its process.
      mkdir "$b"; (cd "$b"; "$p" show 3); TMPDIR="/$b" "$p" show 4
      tr '\\0' '\\n' < "/proc/$("$p" status | cut -d' ' -f1)/environ" | grep -ac "^MARK=$b$"
      "$p" stop | cut -d' ' -f1`;
    const { stdout } = await box.sh(script);
    const lines = stdout
      .trim()
      .split("\n")
      .map((line) => line.split(" ").slice(0, 2).join(" "));
    return [["direct: 1", "daemon: 2", "direct: 3", "direct: 4", "1", "stopped"], lines];
  },

  "a large answer arrives whole": async (box) => {
    await box.start();
    const size = 20_000_000;
    const { stdout } = await box.run(["large", String(size)]);
    return [
      ["daemon: x", size],
      [stdout.slice(0, 9), stdout.trim().length - 8],
    ];
  },

  "calls race with stops and starts": async (box) => {
    const end = Date.now() + 3000;
    const odd = [];
    let calls = 0;
    const call = async () => {
      while (Date.now() < end) {
        const line = await box.text("show", "x");
        calls += 1;
        if (!/^(daemon|direct): x in /.test(line) && !line.includes("daemon-lost")) odd.push(line);
      }
    };
    const restart = async () => {
      while (Date.now() < end) {
        await box.text("start");
        await box.text("stop");
      }
    };
    await Promise.all([call(), call(), call(), restart()]);
    await box.start();
    const one = await until(() => box.processes().length === 1);
    return [
      [[], true, true],
      [odd, calls > 10, one],
    ];
  },
};

/** Runs `names` on `program`, several at a time. */
async function runCases(program, names) {
  const rows = new Map();
  const queue = [...names];
  const worker = async () => {
    for (let name = queue.shift(); name !== undefined; name = queue.shift()) {
      const box = new Box(program);
      try {
        rows.set(name, await CASES[name](box));
      } catch (error) {
        rows.set(name, ["no error", String(error.message)]);
      } finally {
        await box.end();
      }
    }
  };
  await Promise.all(Array.from({ length: 6 }, worker));
  return rows;
}

const same = ([expected, actual]) => JSON.stringify(expected) === JSON.stringify(actual);

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "mara-daemon-"));
const rows = [];
try {
  const sources = copy(scratch, "sources");
  const faulty = copy(scratch, "faulty");
  for (const [name, file, from, to] of FAULTS) {
    const text = fs.readFileSync(path.join(faulty, file), "utf8");
    if (text.split(from).length !== 2)
      throw new Error(
        `${file} does not hold the source of the fault for ${JSON.stringify(name)} once`,
      );
    fs.writeFileSync(
      path.join(faulty, file),
      text.replace(from, () => to),
    );
  }
  const good = async () => {
    // One store, so one after the other.
    const debug = await build(sources, "--dev");
    return [
      ["debug", debug],
      ["release", await build(sources, "--release")],
    ];
  };
  const [programs, broken] = await Promise.all([good(), build(faulty, "--dev")]);
  for (const [mode, program] of programs)
    for (const [name, [expected, actual]] of await runCases(program, Object.keys(CASES)))
      rows.push({ id: `${mode}/${name}`, expected, actual });
  for (const [name, row] of await runCases(
    broken,
    FAULTS.map(([name]) => name),
  ))
    rows.push({
      id: `fault/${name}`,
      expected: "a failed case",
      actual: same(row) ? "a passed case" : "a failed case",
    });
} finally {
  fs.rmSync(scratch, { recursive: true, force: true });
}
const failed = rows.filter(({ expected, actual }) => !same([expected, actual]));
for (const { id, expected, actual } of failed)
  console.error(
    `${id}\n  expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
  );
console.log(JSON.stringify(rows, null, 2));
console.error(`${rows.length - failed.length} of ${rows.length} checks passed`);
process.exitCode = failed.length === 0 ? 0 : 1;
