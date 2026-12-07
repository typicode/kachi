// A Vite plugin: runs kachi on the design system, writes its stylesheet and its React
// components into the application, and again each time a file of the design system changes.
//
//   import { kachi } from "kachi/readers/vite.mjs";
//   export default defineConfig({ plugins: [kachi({ design: "design", out: "src" })] });

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

import { react } from "./react.mjs";

// runs kachi and gives what it printed; its errors are thrown as they are printed
function run(command, args) {
  try {
    return execFileSync(command[0], [...command.slice(1), ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  } catch (error) {
    // kachi ended with a code: what it wrote on stderr is the message; otherwise it did not start
    throw new Error(error.stderr ? error.stderr.trimEnd() : `kachi did not run: ${error.message}`);
  }
}

// a file is only written when its content changes: Vite reloads what is written
function write(file, content) {
  if (existsSync(file) && readFileSync(file, "utf8") === content) return;
  writeFileSync(file, content);
}

// kachi as installed with this reader, in the same package: started by Node, whatever the path is
const INSTALLED = [process.execPath, fileURLToPath(new URL("../bin/kachi.js", import.meta.url))];

// writes design.css and design.ts in out, from the design system in design
// command: how kachi is started, as a program and its first arguments
export function generate({ design, out, command = INSTALLED }) {
  const css = run(command, ["css", design]);
  const model = JSON.parse(run(command, ["json", design]));
  // the components are written out before any file: an error of the reader leaves both as they were
  const components = react(model);
  write(join(out, "design.css"), css);
  write(join(out, "design.ts"), components);
}

export function kachi(options) {
  // the folder to watch, with the separator at its end: design-old is not in design
  const folder = resolve(options.design) + sep;
  return {
    name: "kachi",
    // at the start of a build and of the dev server: an error stops it
    buildStart() {
      generate(options);
    },
    configureServer(server) {
      server.watcher.add(folder);
      server.watcher.on("all", (_event, file) => {
        if (!resolve(file).startsWith(folder) || !file.endsWith(".css")) return;
        try {
          generate(options);
          // the errors of the last run are no longer true
          server.ws.send({ type: "full-reload" });
        } catch (error) {
          // the files stay as they were; the browser shows kachi's errors over the page
          server.ws.send({ type: "error", err: { message: error.message, stack: "", plugin: "kachi" } });
        }
      });
    },
  };
}
