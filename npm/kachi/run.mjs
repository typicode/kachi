// kachi from JavaScript: reads a design system from disk and runs a command on it.
// The command line (bin/kachi.mjs) and the Vite plugin both go through here.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { extname, join } from "node:path";

// kachi itself, as WebAssembly: `mise run wasm` writes it. That file is CommonJS: what it
// exports comes as one object
import wasm from "./wasm/kachi.js";

// the files of the design system in dir, as kachi takes them
function readSources(dir) {
  const read = (file) => readFileSync(join(dir, file), "utf8");
  return {
    // tokens.css is required: reading it fails when it is not there
    tokens: read("tokens.css"),
    // base.css is optional: a key that is undefined is left out of the JSON
    base: existsSync(join(dir, "base.css")) ? read("base.css") : undefined,
    // anything else in components/ is not a component
    components: readdirSync(join(dir, "components"))
      .filter((name) => extname(name) === ".css")
      .map((name) => ({ file: `components/${name}`, source: read(`components/${name}`) })),
  };
}

// runs check, json or css on the design system in dir, and gives { code, stdout, stderr }
// code is 0: done; 1: errors in the design system; 2: the command could not run
export function run(command, dir, color) {
  let sources = "";
  // a command kachi does not know reads no file: it gets the usage
  if (wasm.knows(command)) {
    try {
      sources = JSON.stringify(readSources(dir));
    } catch (error) {
      // a file that cannot be read: Node's message names it
      return { code: 2, stdout: "", stderr: `kachi: ${error.message}\n` };
    }
  }
  return JSON.parse(wasm.run(command, sources, color));
}
