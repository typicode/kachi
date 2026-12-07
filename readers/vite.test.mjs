import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { generate } from "./vite.mjs";

// kachi as built from this project (the tests run from its root)
const command = ["cargo", "run", "-q", "--"];

test("writes the stylesheet and the components of a design system", () => {
  const out = mkdtempSync(join(tmpdir(), "kachi-"));
  generate({ design: "example/design", out, command });
  assert.match(readFileSync(join(out, "design.css"), "utf8"), /^\/\* Written by kachi /);
  assert.match(readFileSync(join(out, "design.ts"), "utf8"), /export function Badge\(props: BadgeProps\): ReactElement \{/);

  // a second run with nothing changed writes nothing: Vite would reload for no reason
  const before = statSync(join(out, "design.ts")).mtimeMs;
  generate({ design: "example/design", out, command });
  assert.equal(statSync(join(out, "design.ts")).mtimeMs, before);
});

test("throws kachi's errors and writes nothing", () => {
  const out = mkdtempSync(join(tmpdir(), "kachi-"));
  assert.throws(() => generate({ design: "tests/broken", out, command }), /@variant tone: no style for danger {2}\[unstyled\]/);
  assert.throws(() => readFileSync(join(out, "design.css")), /ENOENT/);
});

test("writes nothing when the React reader refuses the design system", () => {
  // kachi accepts any event: this reader does not know mouseover
  const design = mkdtempSync(join(tmpdir(), "kachi-"));
  mkdirSync(join(design, "components"));
  writeFileSync(join(design, "tokens.css"), ":root {\n}\n");
  writeFileSync(join(design, "components", "Box.css"), "/**\n * @event mouseover\n */\ndiv[data-component=\"Box\"] {\n}\n");
  const out = mkdtempSync(join(tmpdir(), "kachi-"));
  assert.throws(() => generate({ design, out, command }), /does not know the event mouseover/);
  assert.throws(() => readFileSync(join(out, "design.css")), /ENOENT/);
});

test("says when kachi cannot be started", () => {
  const out = mkdtempSync(join(tmpdir(), "kachi-"));
  assert.throws(() => generate({ design: "example/design", out, command: ["no-such-kachi"] }), /kachi did not run/);
});
