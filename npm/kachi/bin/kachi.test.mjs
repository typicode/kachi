import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { test } from "node:test";

// Only what the script does itself: where each text goes, and the code it ends with.
// What kachi answers is tested in Rust.
// the tests run from the root of the project, on kachi as `mise run wasm` built it

const script = "npm/kachi/bin/kachi.mjs";

function kachi(...args) {
  return spawnSync(process.execPath, [script, ...args], { encoding: "utf8" });
}

test("writes kachi's answer on stdout and ends with 0", () => {
  const result = kachi("check", "example/design");
  assert.match(result.stdout, /^ok: /);
  assert.equal(result.stderr, "");
  assert.equal(result.status, 0);
});

test("writes kachi's errors on stderr and ends with its code", () => {
  const result = kachi("check", "tests/broken");
  assert.equal(result.stdout, "");
  assert.match(result.stderr, / errors\n$/);
  assert.equal(result.status, 1);
});

test("gives the usage without a command, whatever the directory holds", () => {
  // the root of the project has no tokens.css: reading it first would fail
  const result = kachi();
  assert.match(result.stderr, /^usage: /);
  assert.equal(result.status, 2);
});

test("ends quietly when the reader leaves before the end", async () => {
  const child = spawn(process.execPath, [script, "json", "example/design"], { stdio: ["ignore", "pipe", "pipe"] });
  // closed before kachi has written anything: its write fails with EPIPE
  child.stdout.destroy();
  let stderr = "";
  child.stderr.setEncoding("utf8").on("data", (text) => (stderr += text));
  const [code] = await once(child, "close");
  assert.equal(stderr, "");
  assert.equal(code, 0);
});
