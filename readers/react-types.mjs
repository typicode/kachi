// Reads the JSON of `kachi json` and writes TypeScript types for React: a props type per
// component, and a function for each component a view can render.
//
//   kachi json design | node readers/react-types.mjs > design.d.ts

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// the version of kachi's JSON this reader understands
const VERSION = 1;

// a name as a key of a type: quoted when it is not an identifier (aria-label)
const key = (name) => (/^[A-Za-z_$][\w$]*$/.test(name) ? name : JSON.stringify(name));

// info, danger -> "info" | "danger"
const union = (values) => values.map((value) => JSON.stringify(value)).join(" | ");

// the type of an attribute: string, number, boolean, or its values: lazy|eager
const attrType = (type) => (["string", "number", "boolean"].includes(type) ? type : union(type.split("|")));

// a field of a props type, with its text as a doc comment above it
function field(name, optional, type, doc) {
  const comment = doc === "" ? "" : `  /** ${doc.replaceAll("*/", "*\\/")} */\n`;
  return `${comment}  ${key(name)}${optional ? "?" : ""}: ${type};\n`;
}

// A slot takes the props of its component, not an element: the host renders it, so nothing
// else can go there.
function slotField(slot) {
  const props = `${slot.component}Props`;
  if (!slot.multiple) return field(slot.name, slot.optional, props, slot.doc);
  // several: an array; when the slot is required, with one of them at least
  const type = slot.optional ? `readonly ${props}[]` : `readonly [${props}, ...${props}[]]`;
  return field(slot.name, slot.optional, type, slot.doc);
}

function componentTypes(component) {
  let fields = "";
  for (const variant of component.variants) fields += field(variant.name, variant.optional, union(variant.values), variant.doc);
  // a flag is there or not: never required
  for (const flag of component.flags) fields += field(flag.name, true, "boolean", flag.doc);
  for (const attr of component.attrs) fields += field(attr.name, attr.optional, attrType(attr.type), attr.doc);
  for (const slot of component.slots) fields += slotField(slot);
  if (component.content === "any") fields += field("children", false, "ReactNode", component.contentDoc);
  if (component.content === "text") fields += field("children", false, "string", component.contentDoc);

  const doc = component.description === "" ? "" : `/** ${component.description.replaceAll("*/", "*\\/")} */\n`;
  let out = `${doc}export type ${component.name}Props = {\n${fields}};\n`;
  // a component with hosts is rendered by them only: it has props, and no function
  if (component.hosts.length === 0) out += `export declare function ${component.name}(props: ${component.name}Props): ReactElement;\n`;
  return out;
}

// the whole .d.ts, from the model kachi wrote
export function reactTypes(model) {
  if (model.version !== VERSION) {
    throw new Error(`this reader understands version ${VERSION} of kachi's JSON, not version ${model.version}`);
  }
  const header = '// Written by kachi from the design system: do not edit.\nimport type { ReactElement, ReactNode } from "react";\n';
  return [header, ...model.components.map(componentTypes)].join("\n");
}

// run as a script: the JSON on the standard input, the types on the standard output
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    process.stdout.write(reactTypes(JSON.parse(readFileSync(0, "utf8"))));
  } catch (error) {
    console.error(`react-types: ${error.message}`);
    process.exit(1);
  }
}
