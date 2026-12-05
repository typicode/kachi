// Writes the version of Cargo.toml into every npm package, then prints it.
// The release workflow runs it: the packages in git stay at 0.0.0.
const fs = require("node:fs");
const path = require("node:path");

const cargo = fs.readFileSync(path.join(__dirname, "../Cargo.toml"), "utf8");
// The first version line of Cargo.toml is the one of [package]
const version = cargo.match(/^version = "(.+)"$/m)[1];

for (const dir of fs.readdirSync(__dirname)) {
  const file = path.join(__dirname, dir, "package.json");
  if (!fs.existsSync(file)) continue;

  // Replaced in the text, to leave the layout of the file alone
  const text = fs
    .readFileSync(file, "utf8")
    .replace(/"version": ".*"/, `"version": "${version}"`)
    .replace(/("@typicode\/kachi-.+": )".*"/g, `$1"${version}"`);
  fs.writeFileSync(file, text);
}

console.log(version);
