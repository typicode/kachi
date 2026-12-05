#!/usr/bin/env node
const { spawnSync } = require("node:child_process");

const platform = `${process.platform}-${process.arch}`;
const file = process.platform === "win32" ? "kachi.exe" : "kachi";

let binary;
try {
  // npm installed the one platform package whose os and cpu match this machine
  binary = require.resolve(`@typicode/kachi-${platform}/${file}`);
} catch {
  console.error(`kachi: no binary installed for ${platform}`);
  console.error("  fix: install without --omit=optional, on macOS, Linux or Windows");
  process.exit(1);
}

// "inherit": the binary reads and writes the terminal itself
const result = spawnSync(binary, process.argv.slice(2), { stdio: "inherit" });

if (result.error) {
  console.error(`kachi: ${result.error.message}`);
  process.exit(1);
}

// No status when a signal stopped the binary
process.exit(result.status ?? 1);
