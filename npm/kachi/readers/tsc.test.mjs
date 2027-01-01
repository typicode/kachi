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
function project(files = ["design.ts"]) {
  const out = mkdtempSync(join(tmpdir(), "kachi-"));
  symlinkSync(join(app, "node_modules"), join(out, "node_modules"));
  // files, not include: tsc finds nothing to include in a folder with a dot in its name
  writeFileSync(join(out, "tsconfig.json"), JSON.stringify({ extends: join(app, "tsconfig.json"), files }));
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

// what tsc prints for each of these views, a line of view.tsx each: one run of tsc for all of them
function viewErrors(imports, views) {
  const out = project(["view.tsx"]);
  generate({ design: "tests/react", out });
  const lines = views.map((view, index) => `export const view${index} = ${view};`);
  writeFileSync(join(out, "view.tsx"), [`import { ${imports} } from "./design"; export const count = 3;`, ...lines, ""].join("\n"));
  const printed = errors(out);
  return views.map((_, index) => printed.split("\n").find((line) => line.includes(`view.tsx(${index + 2},`)) ?? "");
}

test("tsc accepts a text with numbers in it, and no element", () => {
  const texts = ["Late", "{count}", "{count} late", "Late: {count} of {count}", "{count} <b>late</b>"];
  const found = viewErrors("TextContent", texts.map((text) => `<TextContent>${text}</TextContent>`));
  assert.deepEqual(found.slice(0, 4), ["", "", "", ""]);
  assert.match(found[4], /error TS2322/);
});

test("tsc refuses an aria-* that is not declared, on a component and on a part", () => {
  const found = viewErrors("AriaAttributes, TextContent", [
    '<AriaAttributes aria-label="a" aria-pressed items={[{}]} />',
    '<TextContent aria-label="a">Late</TextContent>',
    // declared: aria-label and aria-pressed; aria-live is fixed in the selector
    '<AriaAttributes aria-label="a" aria-hidden items={[]} />',
    '<AriaAttributes aria-label="a" aria-live="polite" items={[]} />',
    // in a map, TypeScript lets any other prop of a part through
    '<AriaAttributes aria-label="a" items={["b"].map((label) => ({ "aria-label": label }))} />',
  ]);
  assert.equal(found[0], "");
  for (const error of found.slice(1)) assert.match(error, /error TS2322/);
});
