// Reads the JSON of `kachi json` and writes the design system as React components, in
// TypeScript: a props type per component, and the function that renders it. A part has
// neither: its props are written in the type of its host, and its host renders it.
//
//   kachi json design | node readers/react.mjs > design.ts

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// the version of kachi's JSON this reader understands
const VERSION = 1;

// a name as a key of a type: quoted when it is not an identifier (aria-label)
const key = (name) => (/^[A-Za-z_$][\w$]*$/.test(name) ? name : JSON.stringify(name));

// info, danger -> "info" | "danger"
const union = (values) => values.map((value) => JSON.stringify(value)).join(" | ");

// the type of an attribute: string, number, boolean, or its values: lazy|eager
function attrType(type) {
  if (["string", "number", "boolean"].includes(type)) return type;
  const values = type.split("|");
  // true|false: HTML writes aria-invalid="true", and React writes it from a boolean: aria-invalid={invalid}
  if (values.length === 2 && values.includes("true") && values.includes("false")) return "boolean";
  return union(values);
}

// a name of the design system as a prop: header-row -> headerRow
const camel = (name) => name.replace(/-([a-z0-9])/g, (_, letter) => letter.toUpperCase());

// a component as React names it: date-picker -> DatePicker
const pascal = (name) => name.split("-").map((word) => word[0].toUpperCase() + word.slice(1)).join("");

// data-tone, data-full-width: the component's own attributes
const isData = (attr) => attr.name.startsWith("data-");

// an attribute as a prop: data-full-width -> fullWidth; an attribute of the browser keeps HTML's name, aria-label
const prop = (attr) => (isData(attr) ? camel(attr.name.slice("data-".length)) : attr.name);
// the prop of a var: maxWidth for --max-width
const varProp = (item) => camel(item.name.slice("--".length));

// a text as a doc comment above what it is about, or nothing when there is no text
function docComment(doc, indent = "") {
  if (doc === "") return "";
  const lines = doc.replaceAll("*/", "*\\/").split("\n");
  if (lines.length === 1) return `${indent}/** ${lines[0]} */\n`;
  // the lines under a tag: one line of the comment each
  return `${indent}/**\n${lines.map((line) => `${indent} * ${line}\n`).join("")}${indent} */\n`;
}

// a field of a props type, with its text as a doc comment above it
function field(name, optional, type, doc, indent) {
  return `${docComment(doc, indent)}${indent}${key(name)}${optional ? "?" : ""}: ${type};\n`;
}

// A slot takes the props of its part, not an element: the host writes the element, so nothing
// else can go there. The part has no name: its props are written here, in the type of its host.
function slotField(slot, indent) {
  const props = propsType(slot.component, indent, true);
  // several: an array, that can be empty, each with a key if the view has one
  const type = slot.arity === "multiple" ? `readonly Keyed<${props}>[]` : props;
  // what the part's comment says of it is what the slot is for
  return field(camel(slot.name), slot.arity === "optional", type, slot.component.description, indent);
}

// the HTML attributes React spells its own way
const REACT_NAMES = {
  "accept-charset": "acceptCharset", accesskey: "accessKey", allowfullscreen: "allowFullScreen", autocapitalize: "autoCapitalize",
  autocomplete: "autoComplete", autocorrect: "autoCorrect", autofocus: "autoFocus", autoplay: "autoPlay", charset: "charSet",
  class: "className", colspan: "colSpan", contenteditable: "contentEditable", crossorigin: "crossOrigin", datetime: "dateTime",
  enctype: "encType", enterkeyhint: "enterKeyHint", fetchpriority: "fetchPriority", for: "htmlFor", formaction: "formAction",
  formenctype: "formEncType", formmethod: "formMethod", formnovalidate: "formNoValidate", formtarget: "formTarget",
  hreflang: "hrefLang", "http-equiv": "httpEquiv", inputmode: "inputMode", ismap: "isMap", maxlength: "maxLength",
  minlength: "minLength", novalidate: "noValidate", playsinline: "playsInline", popovertarget: "popoverTarget",
  popovertargetaction: "popoverTargetAction", readonly: "readOnly", referrerpolicy: "referrerPolicy", rowspan: "rowSpan",
  spellcheck: "spellCheck", srclang: "srcLang", srcset: "srcSet", tabindex: "tabIndex", usemap: "useMap",
};

// an HTML attribute as React names it: for -> htmlFor
const reactName = (name) => REACT_NAMES[name] ?? name;

// an HTML attribute as a key of the object given to React: for -> htmlFor, aria-label -> "aria-label"
const attribute = (name) => key(reactName(name));

// React's type for an attribute of the component's element: ComponentProps<"input">["readOnly"]
const reactType = (component, name) => `ComponentProps<"${component.element}">[${JSON.stringify(reactName(name))}]`;

// a prop as the function reads it, from where the props are: props.tone, props["aria-label"],
// and for a part props.header.children, item.children
const read = (from, name) => (key(name) === name ? `${from}.${name}` : `${from}[${JSON.stringify(name)}]`);

// a slot as a child of its host: the host writes the part itself, with the props the view gave
// from: where the host's props are; depth: how many arrays of parts are around this one
function slotChild(slot, from, depth, indent) {
  const prop = read(from, camel(slot.name));
  if (slot.arity === "multiple") {
    // an array inside an array names its item another way: item, item2
    const item = depth === 0 ? "item" : `item${depth + 1}`;
    const index = depth === 0 ? "index" : `index${depth + 1}`;
    // an array of elements needs keys: the one the view gave, or else the place in the slot
    const part = element(slot.component, item, { slot: slot.name, key: `${item}.key ?? ${index}` }, depth + 1, indent);
    return `${prop}.map((${item}, ${index}) => ${part})`;
  }
  const part = element(slot.component, prop, { slot: slot.name }, depth, indent);
  return slot.arity === "optional" ? `${prop} && ${part}` : part;
}

// What every component takes without declaring it: the handlers of its element. The type picks them
// from React's props for the element; the function picks them from the props a view gave.
const HANDLERS = [
  "/** What an element can listen to, as React names it: onClick, onChange. Every component takes the handlers of its element. */",
  "export type Handlers<E extends keyof JSX.IntrinsicElements> = Pick<ComponentProps<E>, Extract<keyof ComponentProps<E>, `on${string}`>>;",
  "",
  "// the handlers among the props a view gave: on and a capital, a name no prop of the design system has",
  "// written with no global: a component can be named object, and its function is then Object here",
  "function handlers(props: object): object {",
  "  const given = props as { [name: string]: unknown };",
  "  const found: { [name: string]: unknown } = {};",
  "  for (const name in given) {",
  "    if (/^on[A-Z]/.test(name)) found[name] = given[name];",
  "  }",
  "  return found;",
  "}",
  "",
].join("\n");

// The elements whose value HTML writes inside them: selected on an option, the text of a textarea.
// React takes it as a prop of the element, so there is no attribute to declare: every one of them takes it.
const VALUED = ["select", "textarea"];
const VALUE_PROPS = ["value", "defaultValue"];
const VALUE = [
  "/** The value of a select or of a textarea, as React takes it: HTML writes it inside the element. Every one of them takes it. */",
  'export type Value<E extends "select" | "textarea"> = Pick<ComponentProps<E>, "value" | "defaultValue">;',
  "",
].join("\n");

// An aria-* a component does not declare is not written in the HTML. TypeScript lets a view give any
// attribute with a hyphen: only a type that names it makes it an error. React has the list of them.
const ARIA = [
  "/** The aria-* attributes a component does not declare: a view cannot give them, they would not be in the HTML. */",
  "export type UndeclaredAria<Declared extends string = never> = { [Name in Exclude<keyof AriaAttributes, Declared>]?: never };",
  "",
].join("\n");

// UndeclaredAria, or UndeclaredAria<"aria-label"> for a component that declares this one
function undeclaredAria(component) {
  const declared = component.attrs.map((attr) => attr.name).filter((name) => name.startsWith("aria-"));
  return declared.length === 0 ? "UndeclaredAria" : `UndeclaredAria<${union(declared)}>`;
}

// @content text: what a view can write between the tags with no element in it. {count} late is given
// as an array, [3, " late"]
const TEXT = [
  "/** Text: a string, a number, or both, as in {count} late. */",
  "export type TextContent = string | number | readonly (string | number)[];",
  "",
].join("\n");

// key and ref are React's own: React takes key out of the props, and gives ref to the element as a reference
const REACT_PROPS = ["key", "ref"];

// the props of a component, refused where the design system declares them when React keeps the name,
// or when two have the same once written as props
function checkProps(component) {
  const { attrs, vars, slots } = component;
  // [name, line]: an attribute of the browser keeps HTML's name, the others are written in camelCase
  const props = [...attrs.map((attr) => [prop(attr), attr.line]), ...vars.map((item) => [varProp(item), item.line]), ...slots.map((slot) => [camel(slot.name), slot.line])];
  const seen = new Set(component.content === "none" ? [] : ["children"]);
  for (const [name, line] of props) {
    if (REACT_PROPS.includes(name)) {
      throw new Error(`${component.file}:${line}: ${name} is a prop React keeps for itself; rename it`);
    }
    // onClick, and on-top written onTop: the function would give it to the element as a handler
    if (/^on[A-Z]/.test(name)) {
      throw new Error(`${component.file}:${line}: ${name} is named as React names a handler (on and a capital); rename it`);
    }
    // @attr value string on a select: not an attribute of HTML, and React's prop is already there
    if (VALUED.includes(component.element) && VALUE_PROPS.includes(name)) {
      throw new Error(`${component.file}:${line}: ${name} is a prop every ${component.element} takes from React, with nothing to declare; remove the line`);
    }
    // data-size-2 and data-size2, data-view-box and the attribute viewBox
    if (seen.has(name)) {
      throw new Error(`${component.file}:${line}: ${name} is the name of two props; rename one`);
    }
    seen.add(name);
  }
}

// Handlers<"h2"> & UndeclaredAria & { … }: the props of a component, or of a part: the handlers of its element,
// the aria-* it refuses, then its own
// indent: the indentation of the line the type starts on; short: a part with one prop fits on a line
function propsType(component, indent, short) {
  const { attrs, vars, slots } = component;
  checkProps(component);
  const inner = `${indent}  `;
  // [name, optional, type, doc]
  const props = [];
  // a boolean is there or not: kachi writes it optional
  for (const attr of attrs) props.push([prop(attr), attr.optional, attrType(attr.type), attr.doc]);
  for (const item of vars) props.push([varProp(item), item.optional, item.type, item.doc]);
  if (component.content === "any") props.push(["children", false, "ReactNode", component.contentDoc]);
  if (component.content === "text") props.push(["children", false, "TextContent", component.contentDoc]);
  const tag = JSON.stringify(component.element);
  // what its element gives it: what it can listen to, and its value for a select or a textarea
  const value = VALUED.includes(component.element) ? ` & Value<${tag}>` : "";
  const given = `Handlers<${tag}>${value} & ${undeclaredAria(component)}`;
  // nothing of its own
  if (props.length === 0 && slots.length === 0) return given;
  if (short && slots.length === 0) {
    const [name, optional, type, doc] = props[0];
    // Handlers<"h2"> & UndeclaredAria & { children: TextContent }
    if (props.length === 1 && doc === "") return `${given} & { ${key(name)}${optional ? "?" : ""}: ${type} }`;
  }
  let fields = props.map((prop) => field(...prop, inner)).join("");
  // a slot is written after the props, with the props of its part
  for (const slot of slots) fields += slotField(slot, inner);
  return `${given} & {\n${fields}${indent}}`;
}

function componentType(component) {
  return `${docComment(component.description)}export type ${pascal(component.name)}Props = ${propsType(component, "", false)};\n`;
}

// createElement(…) for a component, or for a part of one
// from: where its props are read: props, props.header, item
// part: nothing for a component; for a part, its slot, and its key when it is one of several
// indent: the indentation of the line the call starts on
function element(component, from, part, depth, indent) {
  // what the element carries: the handlers the view gave; its name, or its slot for a part; what the selector fixes; then what the view chose
  const attributes = [`...handlers(${from})`, part ? `"data-slot": ${JSON.stringify(part.slot)}` : `"data-component": ${JSON.stringify(component.name)}`];
  if (part?.key) attributes.push(`key: ${part.key}`);
  for (const fixed of component.fixed) {
    // select[multiple]: no value is true for React; satisfies has tsc refuse an attribute that is not boolean, img[alt]
    const value = fixed.value === null ? `true satisfies ${reactType(component, fixed.name)}` : JSON.stringify(fixed.value);
    attributes.push(`${attribute(fixed.name)}: ${value}`);
  }
  // React sets the value of a select or a textarea from these; what is undefined is left out
  if (VALUED.includes(component.element)) {
    for (const name of VALUE_PROPS) attributes.push(`${name}: ${read(from, name)}`);
  }
  for (const attr of component.attrs) {
    const value = read(from, prop(attr));
    if (!isData(attr)) {
      // satisfies: tsc refuses a declared type that React's type for this attribute of the element does not take
      attributes.push(`${attribute(attr.name)}: ${value} satisfies ${reactType(component, attr.name)}`);
    } else if (attr.type === "boolean") {
      // an attribute with no value, or no attribute: React leaves out what is undefined
      attributes.push(`${JSON.stringify(attr.name)}: ${value} ? "" : undefined`);
    } else {
      attributes.push(`${JSON.stringify(attr.name)}: ${value}`);
    }
  }
  // a @var is a custom property on the element; React's types do not know custom properties
  if (component.vars.length > 0) {
    const properties = component.vars.map((item) => `${JSON.stringify(item.name)}: ${read(from, varProp(item))}`);
    attributes.push(`style: { ${properties.join(", ")} } as CSSProperties`);
  }

  // what the element holds: its parts in the order they are written, or its content
  const children = component.slots.map((slot) => slotChild(slot, from, depth, `${indent}  `));
  if (component.content !== "none") children.push(read(from, "children"));

  const args = [JSON.stringify(component.element), `{ ${attributes.join(", ")} }`, ...children];
  // a part with no part of its own fits on a line
  if (part && component.slots.length === 0) return `createElement(${args.join(", ")})`;
  return `createElement(\n${args.map((arg) => `${indent}  ${arg},\n`).join("")}${indent})`;
}

function componentFunction(component) {
  const head = `${docComment(component.description)}export function`;
  return `${head} ${pascal(component.name)}(props: ${pascal(component.name)}Props): ReactElement {\n  return ${element(component, "props", undefined, 0, "  ")};\n}\n`;
}

// a component, then its parts and theirs: what the file imports depends on all of them
function withParts(component) {
  return [component, ...component.slots.flatMap((slot) => withParts(slot.component))];
}

// the whole design.ts, from the model kachi wrote
export function react(model) {
  if (model.version !== VERSION) {
    throw new Error(`this reader understands version ${VERSION} of kachi's JSON, not version ${model.version}`);
  }
  const header = "// Written by kachi from the design system: do not edit.\n";
  if (model.components.length === 0) return header;
  // col-2 and col2 are two components for HTML, and one name here
  const named = new Map();
  for (const component of model.components) {
    const name = pascal(component.name);
    if (named.has(name)) {
      throw new Error(`${component.file}: ${name} is the name of two components, this one and ${named.get(name)}; rename one`);
    }
    named.set(name, component.file);
  }
  const all = model.components.flatMap((component) => withParts(component));
  // only what is used is imported: an unused import is an error under noUnusedLocals
  const some = (test) => all.some(test);
  // a slot that takes several is the only place a key is given
  const keyed = some((component) => component.slots.some((slot) => slot.arity === "multiple"));
  const types = [
    "AriaAttributes",
    "ComponentProps",
    some((component) => component.vars.length > 0) && "CSSProperties",
    "JSX",
    keyed && "Key",
    "ReactElement",
    some((component) => component.content === "any") && "ReactNode",
  ].filter(Boolean);
  let imports = `import { createElement } from "react";\nimport type { ${types.join(", ")} } from "react";\n`;
  imports += `\n${HANDLERS}\n${ARIA}`;
  if (some((component) => VALUED.includes(component.element))) imports += `\n${VALUE}`;
  if (some((component) => component.content === "text")) imports += `\n${TEXT}`;
  if (keyed) imports += `\n/** An item of a list: give it a key when the list can change, so that React follows each item. */\nexport type Keyed<T> = T & { key?: Key };\n`;
  // a part is written in its host: in its props type, and in its function
  const components = model.components.map((component) => `${componentType(component)}\n${componentFunction(component)}`);
  return [header + imports, ...components].join("\n");
}

// run as a script: the JSON on the standard input, design.ts on the standard output
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    process.stdout.write(react(JSON.parse(readFileSync(0, "utf8"))));
  } catch (error) {
    console.error(`react: ${error.message}`);
    process.exit(1);
  }
}
