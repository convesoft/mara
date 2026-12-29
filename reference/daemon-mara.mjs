// The cases of `dev verify daemon` on the program itself: each does the same with the Rust build and
// with the port, and returns what a user, a client or the system saw. Both must give the same.

import { once } from "node:events";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { alive, Box, frame, held, until } from "./daemon-box.mjs";

/** Faults in the sources of the port, each with the case that must find it. */
export const FAULTS = [
  [
    "a daemon keeps nothing of its caller's process",
    "blood/mara/daemon/server.blood",
    "if fd > 2 && fd != keep[0]",
    "if fd > 1000 && fd != keep[0]",
  ],
  [
    "what is not private is refused and left as it is",
    "blood/mara/daemon/runtime.blood",
    "if mode != expected { fail",
    "if mode > 0o7777u32 { fail",
  ],
  [
    "a request opens the session of the project that it selects",
    "blood/mara/steps.blood",
    "root: find_root(operation.cwd, operation.project)",
    "root: .None",
  ],
  [
    "a dispatched request that is not answered is lost",
    "blood/mara/daemon/client.blood",
    ".NoReply(pid) => return .Lost { pid, why:",
    ".NoReply(_) => return .Lost { pid: holder, why:",
  ],
];

const PROJECT = { ".mara/config.toml": "format_version = 1\n" };

function write(root, files) {
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, text);
  }
}

/** A box whose working directory is the root of a project. */
export function boxOf(program) {
  const box = new Box(program, ["daemon"]);
  write(box.project, PROJECT);
  return box;
}

/** `value` without what differs between two runs: directories, process IDs and the build's name. */
export const plain = (box, value) =>
  JSON.parse(
    JSON.stringify(value)
      .replaceAll(box.root, "<box>")
      .replace(/process \d+/g, "process <pid>")
      .replace(/(?<="pid\\?":)\d+/g, "0")
      .replace(/[0-9a-f]{16}(?=\.(?:sock|lock))/g, "<key>"),
  );

const JSON_FORM = ["--format", "json"];

/** What `mara daemon ARGS` answers, for people and as JSON. */
async function both(box, ...args) {
  return [await box.daemon(...args), await box.daemon(...args, ...JSON_FORM)];
}

/** Runs a document operation. The port answers none yet, so only what becomes of the daemon counts. */
const request = (box, env, ...global) => box.run([...global, "get", "x"], env);

const running = (box) =>
  until(async () =>
    (await box.daemon("status")).stdout.startsWith("The daemon of this build runs"),
  );

/** The answer of status as JSON. */
const status = async (box) => JSON.parse((await box.daemon("status", ...JSON_FORM)).stdout);

const octal = (file) => (fs.lstatSync(file).mode & 0o7777).toString(8);

const operation = (box, more = {}) => ({
  request: "operation",
  words: ["get"],
  arguments: ["x"],
  options: [],
  supplied: [],
  project: null,
  cwd: box.project,
  umask: 0o022,
  temp_dir: box.temp,
  json: false,
  ...more,
});

/** Runs the shell script `text`, where `$1` is the program. It must succeed. */
async function script(box, text, env) {
  const { status: code, stdout, stderr } = await box.sh(text, env);
  if (code !== 0) throw new Error(`the script ended with ${code}: ${stdout}${stderr}`);
  return stdout;
}

export const CASES = {
  "status, start and stop print what they found": async (box) => {
    const seen = [];
    seen.push(await both(box, "status"), await both(box, "stop"));
    seen.push(await both(box, "start"), await both(box, "status"));
    await request(box);
    await request(box);
    seen.push(await both(box, "status"), await box.daemon("stop"));
    seen.push(await box.daemon("start", ...JSON_FORM), await box.daemon("stop", ...JSON_FORM));
    return [...seen, box.names(), box.processes()];
  },

  "a request opens the session of the project that it selects": async (box) => {
    const at = (name) => path.join(box.root, name);
    for (const name of ["q", "p/below/deeper", "none"]) fs.mkdirSync(at(name), { recursive: true });
    write(at("q"), PROJECT);
    write(at("old"), { ".mara/project.toml": "" });
    write(at("linked"), { x: "" });
    fs.symlinkSync(at("q/.mara"), at("linked/.mara"));
    fs.symlinkSync(at("p/below"), at("link"));
    const seen = [];
    /** The sessions that a start and then a request in `cwd` open. */
    const sessions = async (cwd, ...global) => {
      box.project = at(cwd);
      await box.run([...global, "daemon", "start"]);
      const started = (await status(box)).sessions;
      await request(box, {}, ...global);
      const { sessions: open, served } = await status(box);
      await box.daemon("stop");
      seen.push([cwd, global, started, open, served]);
    };
    await sessions("p");
    await sessions("p/below/deeper");
    await sessions("link");
    await sessions("none");
    await sessions("none", "--project", "../q");
    await sessions("none", "--project", at("link/.."));
    await sessions("p", "--project", "below");
    await sessions("p", "--project", "missing");
    await sessions("old");
    await sessions("linked");
    // A daemon that starts without a session opens one with the first request.
    box.project = at("none");
    await box.start();
    for (const name of ["q", "p", "q"]) await request(box, {}, "--project", at(name));
    return [...seen, await both(box, "status")];
  },

  "direct mode starts no daemon, and a first call starts one for the next": async (box) => {
    await request(box, {}, "--no-daemon");
    for (const env of [{ CI: "x" }, { MARA_NO_DAEMON: "1" }]) await request(box, env);
    await sleep(500);
    const direct = [box.names(), box.processes()];
    // Values that select nothing. Twelve clients at once start one daemon.
    await Promise.all(
      Array.from({ length: 12 }, () => request(box, { CI: "", MARA_NO_DAEMON: "0" })),
    );
    const started = await running(box);
    const settled = await until(() => box.processes().length === 1);
    const before = (await status(box)).served;
    await request(box);
    const { served, sessions } = await status(box);
    await request(box, {}, "--no-daemon");
    return [
      direct,
      started,
      settled,
      served - before,
      sessions,
      (await status(box)).served - served,
    ];
  },

  "a daemon keeps nothing of its caller's process": async (box) => {
    // A caller with a terminal, other open files, an ignored signal, another umask and a directory.
    const inner = path.join(box.root, "inner");
    fs.writeFileSync(
      inner,
      `trap '' HUP USR1; umask 000; exec 7<"$0" 8>"$2" 9>&1; "$1" daemon start\n`,
    );
    const words = `sh '${inner}' '${box.program}' '${path.join(box.root, "other")}'`;
    await script(box, `script -qec "${words}" /dev/null </dev/null`, { SHELL: "/bin/sh" });
    const { pid } = await status(box);
    const [state, , , session, terminal] = fs
      .readFileSync(`/proc/${pid}/stat`, "utf8")
      .split(") ")
      .at(-1)
      .split(" ");
    const text = fs.readFileSync(`/proc/${pid}/status`, "utf8");
    const line = (name) => text.match(new RegExp(`^${name}:\\s*(.*)$`, "m"))[1];
    const files = fs
      .readdirSync(`/proc/${pid}/fd`)
      .map((fd) => fs.readlinkSync(`/proc/${pid}/fd/${fd}`))
      // Each build waits for signals and for changes of files in its own way.
      .filter((file) => !file.startsWith("anon_inode:"))
      .map((file) => file.replace(/\d+\]$/, "]"))
      .sort();
    return {
      state,
      leads: Number(session) === pid,
      terminal,
      files,
      ignored: line("SigIgn"),
      blocked: line("SigBlk"),
      umask: line("Umask"),
      directory: fs.readlinkSync(`/proc/${pid}/cwd`),
      modes: [box.mara, box.socket(), box.socket(".lock")].map(octal),
      holder: Number(fs.readFileSync(box.socket(".lock"), "utf8")) === pid,
    };
  },

  "what is not private is refused and left as it is": async (box) => {
    await box.start();
    await box.daemon("stop");
    const name = path.basename(box.socket(".lock"), ".lock");
    const seen = [];
    let index = 0;
    /** Asks for everything with a new runtime directory that `prepare` spoils. */
    const spoiled = async (title, prepare) => {
      const base = path.join(box.root, `s${index++}`);
      const mara = path.join(base, "mara");
      fs.mkdirSync(mara, { recursive: true, mode: 0o700 });
      const files = { base, mara, lock: `${mara}/${name}.lock`, socket: `${mara}/${name}.sock` };
      const clean = await prepare(files);
      const env = { XDG_RUNTIME_DIR: typeof clean === "string" ? clean : base };
      const answers = [];
      for (const word of ["status", "start", "stop"])
        for (const form of [[], JSON_FORM])
          answers.push(await box.run(["daemon", word, ...form], env));
      // A client neither starts a daemon nor uses the file.
      await request(box, env);
      const left = [files.mara, files.lock, files.socket].map((file) => {
        try {
          const stat = fs.lstatSync(file);
          return [octal(file), stat.isSymbolicLink(), stat.size];
        } catch ({ code }) {
          return code;
        }
      });
      seen.push([title, answers, left]);
      if (typeof clean === "function") await clean();
    };
    const lock = ({ lock: file }, mode = 0o600) => {
      fs.writeFileSync(file, "", { mode });
      fs.chmodSync(file, mode);
    };
    await spoiled("base 0755", ({ base }) => fs.chmodSync(base, 0o755));
    await spoiled("base 1700", ({ base }) => fs.chmodSync(base, 0o1700));
    await spoiled("base is a link", ({ base }) => {
      fs.symlinkSync(base, `${base}l`);
      return `${base}l/`;
    });
    await spoiled("base is relative", () => "run");
    await spoiled("base is a file", ({ base }) => {
      fs.writeFileSync(`${base}f`, "");
      return `${base}f`;
    });
    await spoiled("base is missing", ({ base }) => `${base}m`);
    await spoiled("base of another user", () => "/");
    await spoiled("base is long", ({ base }) => {
      const long = path.join(base, "d".repeat(100));
      fs.mkdirSync(long, { mode: 0o700 });
      return long;
    });
    await spoiled("directory 0750", ({ mara }) => fs.chmodSync(mara, 0o750));
    await spoiled("directory is a link", ({ base, mara }) => {
      fs.renameSync(mara, `${base}/real`);
      fs.symlinkSync(`${base}/real`, mara);
    });
    await spoiled("directory is a file", ({ mara }) => {
      fs.rmdirSync(mara);
      fs.writeFileSync(mara, "");
    });
    await spoiled("lock 0644", (files) => lock(files, 0o644));
    await spoiled("lock 0400", (files) => lock(files, 0o400));
    await spoiled("lock is a link", ({ base, lock: file }) => {
      fs.writeFileSync(`${base}/target`, "kept", { mode: 0o600 });
      fs.symlinkSync(`${base}/target`, file);
    });
    await spoiled("lock is a directory", ({ lock: file }) => fs.mkdirSync(file, { mode: 0o600 }));
    await spoiled("socket is a file", ({ socket }) =>
      fs.writeFileSync(socket, "x", { mode: 0o600 }),
    );
    const listen = async (file, mode) => {
      const server = net.createServer((socket) => socket.destroy()).listen(file);
      await once(server, "listening");
      fs.chmodSync(file, mode);
      return () => void server.close();
    };
    await spoiled("socket 0666", ({ socket }) => listen(socket, 0o666));
    await spoiled("socket is a link", async ({ base, socket }) => {
      const close = await listen(`${base}/real`, 0o600);
      fs.symlinkSync(`${base}/real`, socket);
      return close;
    });
    return [...seen, box.processes()];
  },

  "a request on the socket has the answer of the protocol": async (box) => {
    const key = await box.key();
    const pid = await box.start();
    const settled = async () => {
      await box.daemon("status");
      return held(pid);
    };
    const before = await settled();
    const peer = await box.connect();
    const ask = async (value) => {
      const bytes = Buffer.isBuffer(value) ? value : { version: 1, build: key, ...value };
      return peer.ask(bytes);
    };
    const answers = [];
    for (const text of ["", "{", "[1,]", '"\\ud800"', "nul", '{"a":1} x', "1e999", "[".repeat(200)])
      answers.push(await ask(Buffer.from(text)));
    answers.push(await ask(Buffer.from([0x22, 0xff, 0x22])));
    for (const value of [
      {},
      { version: 2, request: "status" },
      { version: "1", request: "status" },
      { version: null, request: "stop" },
      { build: "x", request: "status" },
      { build: null, request: "stop" },
      { request: "x" },
      { request: 1 },
      { request: "status", more: [1] },
      ...[
        { words: ["get", 1] },
        { words: null },
        { words: [] },
        { words: ["daemon", "stop"] },
        { words: ["project", "init"] },
        { words: ["mcp"] },
        { arguments: 1 },
        { arguments: [1] },
        { arguments: [] },
        { arguments: ["x", "y"] },
        { options: null },
        { options: [["cursor"]] },
        { options: [["cursor", 1]] },
        { options: [["limit", "1"]] },
        { options: [["project", "p"]] },
        { options: [["format", "json"]] },
        { options: [["cursor", "x"]] },
        { words: ["item", "list"], arguments: [], options: [["limit", "101"]] },
        { words: ["item", "list"], arguments: [], options: Array(2).fill(["limit", "1"]) },
        { supplied: 1 },
        { supplied: [["a", { inline: "x" }]] },
        { words: ["query", "execute"], supplied: ["a"] },
        { words: ["query", "execute"], supplied: [["a", 1]] },
        { words: ["query", "execute"], supplied: [["a", { inline: 1 }]] },
        { words: ["query", "execute"], supplied: [["a", { inline: "x", rows: [] }]] },
        { cwd: 1 },
        { project: 1 },
        { json: 1 },
        { umask: 512 },
        { umask: -1 },
        { umask: 1.5 },
        { temp_dir: null },
      ].map((more) => operation(box, more)),
    ])
      answers.push(await ask(value));
    // What an operation prints is its own. The form of its answer and its work is the daemon's.
    const { text, status: code, work, ...rest } = await ask(operation(box));
    answers.push([typeof text, typeof code, Object.keys(work), rest]);
    const ends = [];
    for (const bytes of [
      [0xff, 0xff, 0xff, 0xff],
      [0, 0],
      [0, 0, 0, 9, 1],
      [4, 0, 0, 1],
    ]) {
      const cut = await box.connect();
      cut.socket.end(Buffer.from(bytes));
      ends.push(await cut.read());
    }
    peer.socket.destroy();
    // Forty requests that fail leave no descriptor, thread or child.
    await Promise.all(
      Array.from({ length: 40 }, async (_, index) => {
        const one = await box.connect();
        if (index % 2) one.socket.end(Buffer.from([0, 0, 1, 0, 1]));
        else await one.ask({ version: 1, build: key, ...operation(box, { words: ["x"] }) });
        one.socket.destroy();
      }),
    );
    const same = await until(
      async () => JSON.stringify(await settled()) === JSON.stringify(before),
    );
    return [answers, ends, same, before.children, (await status(box)).served];
  },

  "a dispatched request that is not answered is lost": async (box) => {
    let reply;
    const requests = [];
    await box.stand(async (peer) => {
      const asked = await peer.read();
      if (asked === null) return;
      requests.push({ ...asked, build: asked.build.length });
      if (reply === null) return peer.socket.end();
      for (const part of [reply].flat()) peer.socket.write(frame(part));
      peer.socket.end();
    });
    const seen = [];
    const work = { file_reads: 1, hashes: 1, parses: 1, snapshot_builds: 1, code_scans: 1, subprocess_spawns: 1, check_steps: 1, program_runs: 1 }; // prettier-ignore
    const done = { pid: 5, text: "é\n", failed: false, status: 0, work };
    for (reply of [
      null,
      Buffer.from("x"),
      Buffer.from([0xff]),
      Buffer.alloc(0),
      {},
      [],
      { pid: 5 },
      { pid: "5" },
      { ...done, status: 256 },
      { ...done, failed: 0 },
      { ...done, work: { ...work, hashes: undefined } },
      { working: true },
    ])
      for (const form of [[], JSON_FORM]) seen.push(await box.run(["get", "x", ...form]));
    // What a daemon answers is printed as it is.
    for (reply of [done, { ...done, failed: true, status: 7 }, [{ working: true }, done]])
      for (const form of [[], JSON_FORM]) seen.push(await box.run(["get", "x", ...form]));
    // A daemon that refuses ran nothing, so the request runs here.
    reply = { pid: 5, error: "stopping", message: "" };
    const refused = await box.run(["get", "x"]);
    // What a client sends, in its bytes but for the build.
    reply = done;
    const asks = requests.splice(0).length;
    await script(box, `umask 027; "$1" item list --type a --field b=c --field 'd=é"' --limit 5`);
    await script(box, `TMPDIR=t "$1" --project ../p query execute q --input 'a=x y' --format json`);
    return [...seen, asks, requests, refused.stderr.includes("daemon-lost"), box.processes()];
  },

  "a client names what an answer to it lacks": async (box) => {
    let reply;
    await box.stand(async (peer) => {
      if ((await peer.read()) === null) return;
      if (reply === null) peer.socket.destroy();
      else peer.socket.end(frame(reply));
    });
    const seen = [];
    const http = {
      port: 8,
      token: 't"',
      origins: ["http://b", "http://a"],
      projects: [box.project],
    };
    const good = { pid: 5, sessions: ["/a\n"], served: 2, http: null };
    for (reply of [
      good,
      { ...good, http },
      { ...good, http: undefined, more: 1 },
      { ...good, pid: -1 },
      { ...good, sessions: [1] },
      { ...good, served: "2" },
      { ...good, http: 1 },
      ...Object.keys(http).map((name) => ({ ...good, http: { ...http, [name]: null } })),
      { error: "other-build", message: "why" },
      { error: "x" },
      { error: 1 },
      { error: "stopping" },
      Buffer.from("{"),
    ])
      for (const word of ["status", "stop"]) seen.push(await both(box, word));
    const listener = ["--http", "--allow-project", ".", "--allow-origin", "http://a"];
    for (reply of [good, { ...good, http }]) {
      seen.push(await both(box, "start"), await both(box, "start", ...listener));
      seen.push(await both(box, "start", ...listener, "--allow-origin", "http://b"));
    }
    // It ended before it answered.
    reply = null;
    seen.push(await both(box, "stop"));
    return seen;
  },

  "a daemon that closes every connection is reported after 10 s": async (box) => {
    // After the request, since the error of a client that still writes depends on the moment.
    await box.stand(async (peer) => {
      await peer.read();
      peer.socket.destroy();
    });
    const from = Date.now();
    const answer = await box.daemon("status");
    return [answer, Date.now() - from >= 10_000];
  },

  "a start waits 10 s for a process that holds the lock": async (box) => {
    await box.start();
    await box.daemon("stop");
    const lock = box.socket(".lock");
    const holder = box.sh(`exec flock "${lock}" sleep 30`).catch(() => {});
    if (!(await until(() => box.processes().length >= 1)))
      throw new Error("nothing holds the lock");
    await sleep(200);
    fs.writeFileSync(lock, "77\n");
    const from = Date.now();
    const answer = [await box.daemon("start"), Date.now() - from >= 10_000];
    // Stops what this case started, by its ID.
    for (const pid of box.processes()) process.kill(pid, "SIGKILL");
    await holder;
    return [answer, box.names()];
  },

  "a listener is checked before anything starts": async (box) => {
    fs.writeFileSync(path.join(box.project, "file"), "");
    const seen = [];
    const listener = ["--http", "--allow-origin", "http://a", "--allow-project"];
    for (const project of ["missing", "file", "file/x", ""].slice(0, 3))
      seen.push(await both(box, "start", ...listener, project));
    const origin = ["--http", "--allow-project", ".", "--allow-origin", "http://a/"];
    seen.push(await both(box, "start", "--http"), await both(box, "start", ...origin), box.names());
    await box.start();
    seen.push(await both(box, "start", ...listener, "."), await both(box, "start"));
    return seen;
  },

  "a start that cannot serve leaves nothing": async (box) => {
    const seen = [await box.run(["daemon", "start"], { RUST_MIN_STACK: String(2n ** 62n) })];
    seen.push(box.names(), box.processes());
    fs.mkdirSync(box.socket());
    seen.push(await box.daemon("start"), box.processes());
    fs.rmdirSync(box.socket());
    await box.start();
    return [...seen, box.processes().length];
  },

  "signals, a kill and an idle period end a daemon": async (box) => {
    const seen = [];
    for (const signal of ["SIGTERM", "SIGINT", "SIGHUP", "SIGKILL"]) {
      const pid = await box.start();
      process.kill(pid, signal);
      seen.push([signal, await until(() => !alive(pid)), box.names(), await box.daemon("status")]);
    }
    // Its status does not keep it.
    const pid = await box.start({ MARA_TEST_IDLE_SECONDS: "1" });
    await until(async () => (await box.daemon("status")) && !alive(pid));
    return [...seen, alive(pid), box.names()];
  },

  "a removed working directory stops no command": async (box) => {
    const ask = (words) => `mkdir gone; (cd gone; rmdir ../gone; "$1" ${words}; echo $?) 2>&1`;
    const seen = [];
    for (const words of [
      "daemon status",
      "daemon start --http --allow-origin http://a --allow-project .",
      "daemon start",
      "daemon status --format json",
      "daemon stop",
    ])
      seen.push(await script(box, ask(words)));
    return seen;
  },

  "a closed standard stream is no file of a command": async (box) => {
    const seen = [];
    for (const closed of ["<&-", ">&-", "2>&-", "<&- >&- 2>&-"]) {
      const ask = (words) => script(box, `("$1" ${words} ${closed}; echo $?) 2>&1`);
      const start = await ask("daemon start");
      if (!(await running(box))) throw new Error(`no start with ${closed}: ${start}`);
      const { pid } = await status(box);
      const lock = fs.readFileSync(box.socket(".lock"), "utf8");
      const streams = [0, 1, 2].map((fd) => fs.readlinkSync(`/proc/${pid}/fd/${fd}`));
      seen.push([closed, start, Number(lock) === pid, lock.trim() === lock, streams]);
      for (const words of ["--version", "daemon status", "daemon start", "daemon stop"])
        seen.push(await ask(words));
      seen.push(box.names());
    }
    return [...seen, box.processes()];
  },

  "a program that may only be executed runs a daemon": async (box) => {
    const copy = path.join(box.root, "copy");
    fs.copyFileSync(box.program, copy);
    fs.chmodSync(copy, 0o111);
    box.program = copy;
    // The system hides such a process, so only the lock names it to `end`.
    const holder = () => Number(fs.readFileSync(box.socket(".lock"), "utf8"));
    try {
      const seen = [await both(box, "status"), await both(box, "start")];
      seen.push(alive(holder()));
      await request(box);
      const { served, sessions } = await status(box);
      seen.push(served, sessions, await both(box, "stop"), box.names());
      // A first call starts one too.
      await request(box);
      return [...seen, await running(box), await box.daemon("stop")];
    } finally {
      const pid = box.names().length ? holder() : 0;
      if (pid && alive(pid)) process.kill(pid, "SIGKILL");
    }
  },

  "a directory is found or refused as the system does it": async (box) => {
    const at = (name) => path.join(box.project, name);
    fs.mkdirSync(at("shut/in"), { recursive: true });
    fs.writeFileSync(at("file"), "");
    fs.symlinkSync("loop", at("loop"));
    fs.symlinkSync("..", at("up"));
    const name = "d".repeat(200);
    const listen = '"$1" daemon start --http --allow-origin http://a --allow-project';
    const long = '"$(printf %05000d 0)"';
    /** What `text` prints with each path, in a namespace whose `/proc` is empty when `bare`. */
    const ask = (text, bare) => {
      const all = `exec 2>&1; ${text}`;
      if (!bare) return script(box, all);
      const inner = `mount -t tmpfs none /proc && ${all}`;
      return script(box, `unshare --user --map-root-user --mount sh -c '${inner}' sh "$1"`);
    };
    const seen = [];
    for (const bare of [false, true]) {
      // With `/proc`, Rust would listen for these two.
      const found = bare ? [".", "up"] : [];
      for (const project of [...found, "file", "file/x", "missing", "loop", long])
        seen.push(await ask(`${listen} ${project}; echo $?`, bare));
      seen.push(await ask(`mkdir gone; cd gone; rmdir ../gone; ${listen} .; echo $?`, bare));
      // Longer than PATH_MAX, so each step in and out names one directory.
      const deep = `n=0; while [ $n -lt 25 ]; do mkdir ${name} && cd -P ${name} || exit 1; n=$((n+1)); done`;
      const back = `while [ $n -gt 0 ]; do cd -P .. && rmdir ${name} || exit 1; n=$((n-1)); done`;
      const asks = `${listen} .; echo $?; "$1" daemon start; echo $?; "$1" daemon status; echo $?; "$1" daemon stop; echo $?`;
      seen.push(await ask(`${deep}; ${asks}; ${back}`, bare));
      seen.push(await ask(`cd shut/in; chmod 0 ..; ${asks}; chmod 700 ..`, bare));
    }
    return [...seen, box.processes()];
  },

  "each copy of a program has its own daemon": async (box) => {
    const copy = path.join(box.root, "copy");
    fs.copyFileSync(box.program, copy);
    const first = await box.start();
    const other = box.program;
    box.program = copy;
    const second = await box.start();
    const names = box.names();
    await box.daemon("stop");
    box.program = other;
    return [first !== second, names, alive(first), alive(second), box.names()];
  },
};

/** What only the port does, on its `program`: each case returns [expected, actual]. */
export const PORT_CASES = {
  "the listener for browsers is refused, and nothing starts": async (box) => {
    const args = ["--http", "--allow-origin", "http://a", "--allow-project", "."];
    const { status: code, stderr } = await box.daemon("start", ...args);
    const message =
      "this build in Blood does not run `daemon start --http` yet; use the Rust build";
    return [
      [2, `mara: error[unavailable-operation]: ${message}\n`, [], []],
      [code, stderr, box.names(), box.processes()],
    ];
  },
};

/** The release program does not know the hook of the idle period. */
export const RELEASE_CASES = {
  "the hook of the idle period changes nothing": async (box) => {
    const pid = await box.start({ MARA_TEST_IDLE_SECONDS: "1" });
    await sleep(3000);
    return [true, alive(pid)];
  },
};

/** A defect in one operation of the port: `get` traps in its step. */
export const TRAP = [
  "blood/mara/cli/served.blood",
  "    let reply = Reply.new(outcome, request.json)\n",
  '    assert request.words != ["get"]\n    let reply = Reply.new(outcome, request.json)\n',
];

/** The cases on a program with that defect. */
export const TRAP_CASES = {
  "forty trapped requests leave nothing in the daemon": async (box) => {
    const pid = await box.start();
    await box.run(["search", "x"]);
    const settled = async () => {
      await box.daemon("status");
      return held(pid);
    };
    const before = await settled();
    const answers = await Promise.all(Array.from({ length: 40 }, () => request(box)));
    const lost = answers.filter(
      ({ status: code, stderr }) => code === 1 && stderr.includes("error[daemon-lost]: "),
    ).length;
    const same = await until(
      async () => JSON.stringify(await settled()) === JSON.stringify(before),
    );
    // The same process still serves, and counts none of them as answered.
    const next = await box.run(["search", "x"]);
    const { pid: still, served } = await status(box);
    return [
      [40, true, before, 2, pid, 2],
      [lost, same, await settled(), next.status, still, served],
    ];
  },

  "a trap ends a direct call as a panic does": async (box) => {
    const { status: code, stdout, stderr } = await request(box, {}, "--no-daemon");
    return [
      [101, "", "mara: a defect ended `get`\n", []],
      [code, stdout, stderr, box.names()],
    ];
  },
};
