// Processes of a daemon in directories of their own, for the checks of `dev verify daemon`.

import { once } from "node:events";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { run } from "./blood-copy.mjs";

/**
 * Whether a process still runs. One that exits closes its connections a moment before it is a zombie,
 * and runs nothing more by then: `PF_EXITING` tells it.
 */
export const alive = (pid) => {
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

export async function until(test, milliseconds = 10_000) {
  for (const end = Date.now() + milliseconds; Date.now() < end; await sleep(10))
    if (await test()) return true;
  return false;
}

export const frame = (value) => {
  const payload = Buffer.isBuffer(value) ? value : Buffer.from(JSON.stringify(value));
  const head = Buffer.alloc(4);
  head.writeUInt32BE(payload.length);
  return Buffer.concat([head, payload]);
};

/** Frames of a socket, read in order: null at its end. */
export class Peer {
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

const boxes = new Set();

/** Ends at once what cases that did not end have left, for a run that is over. */
export const abandon = () => {
  for (const box of boxes) {
    for (const pid of box.processes()) {
      try {
        process.kill(pid, "SIGKILL");
      } catch {
        // It has ended meanwhile.
      }
    }
    fs.rmSync(box.root, { recursive: true, force: true });
  }
};

/** Directories of one case, and the processes that it started. */
export class Box {
  /** `words` go before `start`, `status` and `stop` on the command line of `program`. */
  constructor(program, words = []) {
    this.program = program;
    this.words = words;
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
    boxes.add(this);
  }

  options(env = {}) {
    return { cwd: this.project, env: { ...this.env, ...env } };
  }

  run(args, env) {
    return run(this.program, args, this.options(env));
  }

  /** `start`, `status` or `stop`. */
  daemon(...args) {
    return this.run([...this.words, ...args]);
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
    const { stdout, stderr } = await this.run([...this.words, "start"], env);
    const [, pid] = /^(?:started|running|.* process) (\d+)\.?$/m.exec(stdout) ?? [];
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
    await this.daemon("stop");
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
    const box = new Box(this.program, this.words);
    try {
      let key;
      await box.stand(async (peer) => {
        key = (await peer.read()).build;
        peer.socket.end(frame({ version: 1, pid: 1, error: "x", message: "x" }));
      });
      await box.daemon("status");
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
    boxes.delete(this);
  }
}

/** Descriptors, threads and children of a process. A thread may end meanwhile, and has no children then. */
export const held = (pid) => {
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
