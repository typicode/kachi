#!/usr/bin/env node
// kachi as a command: reads the design system, gives it to kachi, prints what it answers.
const { existsSync, readdirSync, readFileSync } = require("node:fs");
const { extname, join } = require("node:path");

// kachi itself, as WebAssembly: `mise run wasm` writes it
const { knows, run } = require("../wasm/kachi.js");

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

// without a directory, the design system is the current one
const [command = "", dir = "."] = process.argv.slice(2);

let sources = "";
// a command kachi does not know reads no file: it gets the usage
if (knows(command)) {
  try {
    sources = JSON.stringify(readSources(dir));
  } catch (error) {
    // a file that cannot be read: Node's message names it
    console.error(`kachi: ${error.message}`);
    // 2: the command could not run
    process.exit(2);
  }
}

// colors only when a person reads the errors: not in a file, a pipe, or with NO_COLOR set
const color = process.stderr.isTTY === true && !("NO_COLOR" in process.env);
const output = JSON.parse(run(command, sources, color));
// the reader left before the end (kachi json | head): nothing more to write, and nothing wrong
process.stdout.on("error", (error) => {
  if (error.code !== "EPIPE") throw error;
});
process.stdout.write(output.stdout);
process.stderr.write(output.stderr);
// not process.exit: it could end the program before a long text has left through a pipe
process.exitCode = output.code;
