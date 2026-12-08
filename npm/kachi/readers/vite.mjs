// A Vite plugin: runs kachi on the design system, writes its stylesheet and its React
// components into the application, and again each time a file of the design system changes.
//
//   import { kachi } from "kachi/readers/vite.mjs";
//   export default defineConfig({ plugins: [kachi({ design: "design", out: "src" })] });

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve, sep } from "node:path";

import { run } from "../run.mjs";
import { react } from "./react.mjs";

// what kachi printed for this command; its errors are thrown as they are printed
function kachiOutput(command, design) {
  // no color: the errors are shown in Vite's own page and terminal
  const output = run(command, design, false);
  if (output.code !== 0) throw new Error(output.stderr.trimEnd());
  return output.stdout;
}

// a file is only written when its content changes: Vite reloads what is written
function write(file, content) {
  if (existsSync(file) && readFileSync(file, "utf8") === content) return;
  writeFileSync(file, content);
}

// writes design.css and design.ts in out, from the design system in design
export function generate({ design, out }) {
  const css = kachiOutput("css", design);
  const model = JSON.parse(kachiOutput("json", design));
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
