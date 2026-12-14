// A Node process that holds one client of the Node library: it imports the library by its name
// through the module of the test given as its first argument, creates a client with the options
// given as JSON in its second, and runs each call its parent sends. A call marked `timed` starts a
// 10 ms interval timer just before it and records when the call starts, returns its promise,
// runs each callback and settles, by Node's monotonic clock.

const [library, options] = process.argv.slice(2);
const { createClient, MaraError } = await import(library);
const client = createClient(JSON.parse(options));

process.on("message", async ({ id, name, args, options, timed, chdir }) => {
  if (chdir !== undefined) {
    process.chdir(chdir);
    process.send({ id });
    return;
  }
  let promise;
  let threw;
  const callbacks = [];
  const timer = timed ? setInterval(() => callbacks.push(performance.now()), 10) : undefined;
  const called = performance.now();
  try {
    promise = client.run(name, args ?? undefined, options ?? undefined);
  } catch (error) {
    threw = String(error);
  }
  const returned = timed ? performance.now() : undefined;
  const promised = promise instanceof Promise && threw === undefined;
  const times = () => {
    clearInterval(timer);
    return timed ? { called, returned, callbacks, settled: performance.now() } : undefined;
  };
  try {
    const result = await promise;
    process.send({ id, promised, result, times: times() });
  } catch (error) {
    const { code, message, diagnostics, reply, stats } = error;
    process.send({
      id,
      promised,
      times: times(),
      error: { maraError: error instanceof MaraError, code, message, diagnostics, reply, stats, threw },
    });
  }
});
