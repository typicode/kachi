// The components the React reader writes are TypeScript: the other tests compare their text,
// these give it to tsc, with the settings of example/app.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { generate } from "./vite.mjs";

// the tests run from the root of the project, on kachi as `mise run wasm` built it.
// tsc and the types of React are those of the example: `npm install` in example/app
const app = resolve("example/app");
const tsc = join(app, "node_modules/typescript/bin/tsc");

// what tsc prints for a project: nothing when every file is right
function errors(project) {
  assert.ok(existsSync(tsc), "no tsc: run npm install in example/app");
  const done = spawnSync(process.execPath, [tsc, "--noEmit", "--pretty", "false", "-p", project], { encoding: "utf8" });
  // a tsc that did not run printed nothing either
  assert.equal(done.error, undefined);
  return done.stdout + done.stderr;
}

// a folder outside the application, for the design.ts of a test: it finds React through a link,
// and takes the settings of example/app
function project() {
  const out = mkdtempSync(join(tmpdir(), "kachi-"));
  symlinkSync(join(app, "node_modules"), join(out, "node_modules"));
  // files, not include: tsc finds nothing to include in a folder with a dot in its name
  writeFileSync(join(out, "tsconfig.json"), JSON.stringify({ extends: join(app, "tsconfig.json"), files: ["design.ts"] }));
  return out;
}

test("tsc reports what is wrong in a file it is given", () => {
  // without this, a test that reads nothing would pass as one that finds nothing
  const out = project();
  writeFileSync(join(out, "design.ts"), 'export const size: number = "large";\n');
  assert.match(errors(out), /design\.ts\(1,14\): error TS2322/);
});

test("the components of the example are accepted by tsc, with the application that uses them", () => {
  // the files the Vite plugin writes: left as they are when nothing changed
  generate({ design: "example/design", out: join(app, "src") });
  assert.equal(errors(app), "");
});

test("the components of a design system the reader could trip on are accepted by tsc", () => {
  // tests/react: components named after what the file uses itself, Object, ReactElement, Handlers
  const out = project();
  generate({ design: "tests/react", out });
  assert.equal(errors(out), "");
});
