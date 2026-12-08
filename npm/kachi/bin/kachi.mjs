#!/usr/bin/env node
// kachi as a command: kachi <check|json|css> [dir]
import { run } from "../run.mjs";

// without a directory, the design system is the current one
const [command = "", dir = "."] = process.argv.slice(2);
// colors only when a person reads the errors: not in a file, a pipe, or with NO_COLOR set
const color = process.stderr.isTTY === true && !("NO_COLOR" in process.env);
const output = run(command, dir, color);

// the reader left before the end (kachi json | head): nothing more to write, and nothing wrong
process.stdout.on("error", (error) => {
  if (error.code !== "EPIPE") throw error;
});
process.stdout.write(output.stdout);
process.stderr.write(output.stderr);
// not process.exit: it could end the program before a long text has left through a pipe
process.exitCode = output.code;
