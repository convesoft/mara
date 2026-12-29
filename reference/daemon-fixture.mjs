// The cases of `dev verify daemon` on blood/fixture, which serves test operations through
// blood/mara/daemon: they wait, trap, write and evaluate on request, which no operation of Mara does.

import { once } from "node:events";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { run } from "./blood-copy.mjs";
import { alive, Box, frame, held, until } from "./daemon-box.mjs";

const SERVER = "blood/mara/daemon/server.blood";
/** Faults in the sources, each with the case that must find it. */
export const FAULTS = [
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

/** Builds the fixture in `copy`, as scripts/blood builds the program of Mara, and returns it. */
export async function build(copy, mode) {
  copy.edit("blood/workspace.blood", "members: [", 'members: ["fixture", ');
  const out = copy.file(`fixture${mode}`);
  fs.mkdirSync(out);
  const [library, header] = ["fixture.a", "fixture.h"].map((name) => path.join(out, name));
  const program = path.join(out, "fixture");
  const steps = [
    () => copy.blood(["build", "fixture", mode, "--emit", "staticlib", "--emit-header", header, "-o", library]),
    () => run(process.env.BLOOD_CC || "clang", ["-O1", `-I${out}`, copy.file("blood/fixture/host.c"), library, "-lm", "-ldl", "-lpthread", "-o", program], { cwd: out }),
  ]; // prettier-ignore
  for (const step of steps) {
    const { status, stdout, stderr } = await step();
    if (status !== 0) throw new Error(`the fixture does not build: ${stdout}${stderr}`);
  }
  return program;
}

export const boxOf = (program) => new Box(program);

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

/** Each case returns [expected, actual]. */
export const CASES = {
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
