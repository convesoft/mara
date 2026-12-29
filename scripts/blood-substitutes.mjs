// Artifacts that load and start as those of the port do, and answer nothing. A test that passes on
// them asserts nothing that the port answers (ADR-PORT-REPORTS). Rust's own compiler builds them.

import fs from "node:fs";
import path from "node:path";
import { run, stop } from "./blood-process.mjs";

const executable = "fn main() { std::process::exit(97) }\n";

// The linker makes this function, which only prepares the memory of a module.
const byLinker = "__wasm_call_ctors";

const numbers = ["i32", "i64", "f32", "f64"];

/**
 * A WebAssembly module whose exported `functions` have the signatures of the artifact's, which
 * JavaScript can inspect without a call, and all trap, except that of the linker.
 */
const browserModule = (functions) =>
  functions
    .filter(({ name }) => name !== byLinker)
    .map(({ name, type: { parameters, results } }, index) => {
      if (
        results.length > 1 ||
        ![...parameters, ...results].every((type) => numbers.includes(type))
      ) {
        stop(`no substitute has the signature of ${name}: (${parameters}) -> (${results})`);
      }
      const inputs = parameters.map((type) => `_: ${type}`).join(", ");
      const output = results.map((type) => ` -> ${type}`).join("");
      return (
        `#[unsafe(export_name = ${JSON.stringify(name)})]\n` +
        `pub extern "C" fn f${index}(${inputs})${output} { core::arch::wasm32::unreachable() }\n`
      );
    })
    .join("");

/** A Node addon whose exported `functions` all throw. */
const nodeAddon = (functions) => `use std::ffi::{c_char, c_void};
type Value = *mut c_void;
type Callback = unsafe extern "C" fn(Value, Value) -> Value;
unsafe extern "C" {
    fn napi_throw_error(env: Value, code: *const c_char, message: *const c_char) -> i32;
    fn napi_create_function(
        env: Value, name: *const c_char, length: usize, call: Callback, data: Value, made: *mut Value,
    ) -> i32;
    fn napi_set_named_property(env: Value, object: Value, name: *const c_char, value: Value) -> i32;
}
unsafe extern "C" fn fail(env: Value, _: Value) -> Value {
    unsafe { napi_throw_error(env, std::ptr::null(), c"a substitute answers nothing".as_ptr()) };
    std::ptr::null_mut()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn napi_register_module_v1(env: Value, exports: Value) -> Value {
    let names: &[&std::ffi::CStr] = &[${functions.map((name) => `c${JSON.stringify(name)}`).join(", ")}];
    for name in names {
        let mut made = std::ptr::null_mut();
        unsafe {
            napi_create_function(env, name.as_ptr(), usize::MAX, fail, std::ptr::null_mut(), &mut made);
            napi_set_named_property(env, exports, name.as_ptr(), made);
        }
    }
    exports
}
`;

/** The names of the functions that a Node addon exports: none if Node cannot load it. */
async function addonFunctions(file) {
  const script =
    "const at = { exports: {} }; try { process.dlopen(at, process.argv[1]) } catch {}" +
    "const names = Object.keys(at.exports).filter((name) => typeof at.exports[name] === 'function');" +
    "process.stdout.write(JSON.stringify(names));";
  return JSON.parse((await run(process.execPath, ["-e", script, file])).stdout);
}

/** The functions that a WebAssembly module exports, each with its `type`. */
async function browserFunctions(file) {
  const script =
    "const module = new WebAssembly.Module(fs.readFileSync(process.argv[1]));" +
    "const all = WebAssembly.Module.exports(module).filter(({ kind }) => kind === 'function');" +
    "process.stdout.write(JSON.stringify(all));";
  // Only with this option does V8 give the types.
  const args = ["--experimental-wasm-type-reflection", "-e", script, file];
  return JSON.parse((await run(process.execPath, args)).stdout);
}

/**
 * Builds the substitute `output` for the artifact `name`, which is `file`, with the Rust toolchain
 * of `checkout`.
 */
export async function buildSubstitute(checkout, name, file, output) {
  let [source, options] = [executable, []];
  if (name === "addon") {
    source = nodeAddon(await addonFunctions(file));
    // Node has the functions that an addon calls.
    const isMac = process.platform === "darwin";
    options = ["--crate-type", "cdylib"];
    if (isMac) options.push("-Clink-arg=-Wl,-undefined,dynamic_lookup");
  } else if (name === "browser") {
    const functions = await browserFunctions(file);
    source = browserModule(functions);
    options = ["--crate-type", "cdylib", "--target", "wasm32-unknown-unknown"];
    if (functions.some((each) => each.name === byLinker))
      options.push(`-Clink-arg=--export=${byLinker}`);
  }
  fs.mkdirSync(path.dirname(output), { recursive: true });
  fs.writeFileSync(`${output}.rs`, source);
  const args = ["--edition", "2024", "--crate-name", "substitute", ...options, "-o", output];
  await run("rustc", [...args, `${output}.rs`], { cwd: checkout });
}
