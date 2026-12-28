// The Node process in which reference/benchmark-hosts.mjs times one addon, `process.argv[2]`. It
// answers one message, {calls: [{name, args, direct, save}], root}, and stays until its parent ends it.
// Every call is timed here, so that no message between the two processes counts.

import fs from "node:fs";

process.once("message", async ({ calls, root }) => {
  const times = [];
  const answers = [];
  const loading = performance.now();
  const addon = { exports: {} };
  process.dlopen(addon, process.argv[2]);
  for (const { name, args, direct, save } of calls) {
    if (save) fs.writeFileSync(save.file, save.contents);
    const start = times.length ? performance.now() : loading;
    const answer = await addon.exports.call(name, JSON.stringify(args), root, root, direct);
    times.push(performance.now() - start);
    // The stats count work and are no part of the result.
    const { stats: _, ...result } = JSON.parse(answer);
    answers.push(result);
  }
  process.send({ times, answers });
});
