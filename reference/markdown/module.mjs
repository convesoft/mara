// Runs the WebAssembly module of `docprobe`, without imports, on a thread of its own.

import { parentPort, workerData } from "node:worker_threads";

const { module, input, full, size } = workerData;
const { exports } = new WebAssembly.Instance(module, {});
exports.__wasm_call_ctors?.();
const from = exports.blood_alloc(input.length + 1, 16) >>> 0;
const to = exports.blood_alloc(size, 16) >>> 0;
if (!from || !to) throw new Error("the WebAssembly module has no memory");
new Uint8Array(exports.memory.buffer).set(input, from);
const length = Number(exports.docprobe_run(from, input.length, full ? 1 : 0, to, size));
if (length > size) throw new Error(`the WebAssembly module answers with ${length} bytes`);
parentPort.postMessage(new Uint8Array(exports.memory.buffer.slice(to, to + length)));
