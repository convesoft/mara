// A Node process that holds one client of the Node library: it imports the library by its name
// through the module of the test given as its first argument, creates a client with the options
// given as JSON in its second, and runs each call its parent sends. A call marked `timed` starts a
// 10 ms interval timer just before it and records when the call starts, returns its promise,
// runs each callback and settles, by Node's monotonic clock.

import type { Json } from "./hosts.ts";
import type { Request } from "./library.ts";

const [library, options] = process.argv.slice(2);
const { createClient, MaraError } = await import(library);
/** Sends the parent, which forked this process, an answer. */
const send = (answer: Json) => process.send!(answer);
const client = createClient(JSON.parse(options));

/** What a call failed with, for the parent. */
const failure = (error: Json) => {
  const { code, message, diagnostics, reply, stats } = error;
  return { maraError: error instanceof MaraError, code, message, diagnostics, reply, stats };
};

process.on("message", async ({ id, name, args, options, timed, chdir }: Request) => {
  if (chdir !== undefined) {
    process.chdir(chdir);
    send({ id });
    return;
  }
  let promise: Json;
  const callbacks: number[] = [];
  const timer = timed ? setInterval(() => callbacks.push(performance.now()), 10) : undefined;
  const called = performance.now();
  try {
    promise = client.run(name, args ?? undefined, options ?? undefined);
  } catch (error) {
    clearInterval(timer);
    send({ id, promised: false, error: failure(error) });
    return;
  }
  const returned = timed ? performance.now() : undefined;
  const promised = promise instanceof Promise;
  const times = () => {
    clearInterval(timer);
    return timed ? { called, returned, callbacks, settled: performance.now() } : undefined;
  };
  try {
    const result = await promise;
    send({ id, promised, result, times: times() });
  } catch (error) {
    send({ id, promised, times: times(), error: failure(error) });
  }
});
