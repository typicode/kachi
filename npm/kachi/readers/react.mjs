// Reads the JSON of `kachi json` and writes the design system as React components, in
// TypeScript: a props type per component, and the function that renders it.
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
const attrType = (type) => (["string", "number", "boolean"].includes(type) ? type : union(type.split("|")));

// a text as a doc comment on its own line, or nothing when there is no text
const docComment = (doc, indent = "") => (doc === "" ? "" : `${indent}/** ${doc.replaceAll("*/", "*\\/")} */\n`);

// a field of a props type, with its text as a doc comment above it
function field(name, optional, type, doc) {
  return `${docComment(doc, "  ")}  ${key(name)}${optional ? "?" : ""}: ${type};\n`;
}

// A slot takes the props of its part, not an element: the host renders it, so nothing
// else can go there.
function slotField(slot) {
  if (!slot.multiple) return field(slot.name, slot.optional, `${slot.component.name}Props`, slot.doc);
  // several: an array, each with a key if the view has one; when the slot is required, one at least
  const props = `Keyed<${slot.component.name}Props>`;
  const type = slot.optional ? `readonly ${props}[]` : `readonly [${props}, ...${props}[]]`;
  return field(slot.name, slot.optional, type, slot.doc);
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

// the events this reader can write, as React names their handlers: kachi itself keeps no list
const REACT_EVENTS = {
  click: "onClick", dblclick: "onDoubleClick", contextmenu: "onContextMenu", mousedown: "onMouseDown", mouseup: "onMouseUp", mouseenter: "onMouseEnter", mouseleave: "onMouseLeave", mousemove: "onMouseMove",
  pointerdown: "onPointerDown", pointerup: "onPointerUp", pointermove: "onPointerMove", pointerenter: "onPointerEnter", pointerleave: "onPointerLeave", pointercancel: "onPointerCancel",
  keydown: "onKeyDown", keyup: "onKeyUp", focus: "onFocus", blur: "onBlur",
  change: "onChange", input: "onInput", beforeinput: "onBeforeInput", submit: "onSubmit", reset: "onReset", invalid: "onInvalid", select: "onSelect",
  copy: "onCopy", cut: "onCut", paste: "onPaste", scroll: "onScroll", wheel: "onWheel", load: "onLoad", error: "onError",
  toggle: "onToggle", close: "onClose", cancel: "onCancel", animationend: "onAnimationEnd", transitionend: "onTransitionEnd",
};

// the handler of an event: click -> onClick
function handler(event) {
  const name = REACT_EVENTS[event.name];
  if (name === undefined) throw new Error(`this reader does not know the event ${event.name}`);
  return name;
}

// an HTML attribute as React names it: for -> htmlFor
const reactName = (name) => REACT_NAMES[name] ?? name;

// an HTML attribute as a key of the object given to React: for -> htmlFor, aria-label -> "aria-label"
const attribute = (name) => key(reactName(name));

// React's type for an attribute of the component's element: ComponentProps<"input">["readOnly"]
const reactType = (component, name) => `ComponentProps<"${component.element}">[${JSON.stringify(reactName(name))}]`;

// a prop as the function reads it: props.tone, props["aria-label"]
const read = (name) => (key(name) === name ? `props.${name}` : `props[${JSON.stringify(name)}]`);

// a slot as a child of its host: the host renders the part, with the props the view gave
function slotChild(slot) {
  const prop = read(slot.name);
  const part = slot.component.name;
  if (slot.multiple) {
    // an array of elements needs keys: the one the view gave, or else the place in the slot
    const items = slot.optional ? `${prop}?` : prop;
    return `${items}.map((item, index) => createElement(${part}, { ...item, key: item.key ?? index }))`;
  }
  const element = `createElement(${part}, ${prop})`;
  return slot.optional ? `${prop} && ${element}` : element;
}

// key and ref are React's own: React takes key out of the props, and gives ref to the element as a reference
const REACT_PROPS = ["key", "ref"];

// a prop of the component, refused where the design system declares it when React keeps its name
function checkProp(component, prop) {
  if (REACT_PROPS.includes(prop.name)) {
    throw new Error(`${component.file}:${prop.line}: ${prop.name} is a prop React keeps for itself; rename it`);
  }
}

function componentType(component) {
  const { variants, flags, attrs, values, slots } = component;
  for (const prop of [...variants, ...flags, ...attrs, ...values, ...slots]) checkProp(component, prop);
  let fields = "";
  for (const variant of component.variants) fields += field(variant.name, variant.optional, union(variant.values), variant.doc);
  // a flag is there or not: never required
  for (const flag of component.flags) fields += field(flag.name, true, "boolean", flag.doc);
  for (const attr of component.attrs) fields += field(attr.name, attr.optional, attrType(attr.type), attr.doc);
  for (const value of component.values) fields += field(value.name, value.optional, value.type, value.doc);
  // a handler is typed as React types it for the element: the event of a button's click
  for (const event of component.events) {
    const name = handler(event);
    fields += field(name, true, `ComponentProps<"${component.element}">["${name}"]`, event.doc);
  }
  for (const slot of component.slots) fields += slotField(slot);
  if (component.content === "any") fields += field("children", false, "ReactNode", component.contentDoc);
  if (component.content === "text") fields += field("children", false, "string", component.contentDoc);
  return `${docComment(component.description)}export type ${component.name}Props = {\n${fields}};\n`;
}

function componentFunction(component) {
  // what the element carries: its name, what the selector fixes, then what the view chose
  const attributes = [`"data-component": ${JSON.stringify(component.name)}`];
  for (const fixed of component.fixed) {
    // select[multiple]: no value is true for React; satisfies has tsc refuse an attribute that is not boolean, img[alt]
    const value = fixed.value === null ? `true satisfies ${reactType(component, fixed.name)}` : JSON.stringify(fixed.value);
    attributes.push(`${attribute(fixed.name)}: ${value}`);
  }
  for (const variant of component.variants) attributes.push(`${JSON.stringify(variant.attribute)}: ${read(variant.name)}`);
  // a flag is an attribute with no value, or no attribute: React leaves out what is undefined
  for (const flag of component.flags) attributes.push(`${JSON.stringify(flag.attribute)}: ${read(flag.name)} ? "" : undefined`);
  // satisfies: tsc refuses a declared type that React's type for this attribute of the element does not take
  for (const attr of component.attrs) {
    attributes.push(`${attribute(attr.name)}: ${read(attr.name)} satisfies ${reactType(component, attr.name)}`);
  }
  for (const event of component.events) attributes.push(`${handler(event)}: ${read(handler(event))}`);
  // a value is a custom property on the element; React's types do not know custom properties
  if (component.values.length > 0) {
    const properties = component.values.map((value) => `${JSON.stringify(value.property)}: ${read(value.name)}`);
    attributes.push(`style: { ${properties.join(", ")} } as CSSProperties`);
  }

  // what the element holds: its parts in the order they are written, or its content
  const children = component.slots.map(slotChild);
  if (component.content !== "none") children.push(read("children"));

  const lines = [JSON.stringify(component.element), `{ ${attributes.join(", ")} }`, ...children];
  const body = lines.map((line) => `    ${line},\n`).join("");
  // only the name and the fixed attributes are not read from the props; a parameter nothing
  // reads is an error under noUnusedParameters
  const reads = attributes.length > 1 + component.fixed.length || children.length > 0;
  const params = reads ? `props: ${component.name}Props` : "";
  // a part is rendered by its host only: its function is not exported
  const head = component.part ? "function" : `${docComment(component.description)}export function`;
  return `${head} ${component.name}(${params}): ReactElement {\n  return createElement(\n${body}  );\n}\n`;
}

// a component, then its parts and theirs: a part is written as any component is, after its host
function withParts(component, part = false) {
  return [{ ...component, part }, ...component.slots.flatMap((slot) => withParts(slot.component, true))];
}

// the whole design.ts, from the model kachi wrote
export function react(model) {
  if (model.version !== VERSION) {
    throw new Error(`this reader understands version ${VERSION} of kachi's JSON, not version ${model.version}`);
  }
  const header = "// Written by kachi from the design system: do not edit.\n";
  if (model.components.length === 0) return header;
  const all = model.components.flatMap((component) => withParts(component));
  // only what is used is imported: an unused import is an error under noUnusedLocals
  const some = (test) => all.some(test);
  // a slot that takes several is the only place a key is given
  const keyed = some((component) => component.slots.some((slot) => slot.multiple));
  const types = [
    some((component) => component.events.length > 0 || component.attrs.length > 0 || component.fixed.some((fixed) => fixed.value === null)) &&
      "ComponentProps",
    some((component) => component.values.length > 0) && "CSSProperties",
    keyed && "Key",
    "ReactElement",
    some((component) => component.content === "any") && "ReactNode",
  ].filter(Boolean);
  let imports = `import { createElement } from "react";\nimport type { ${types.join(", ")} } from "react";\n`;
  if (keyed) imports += `\n/** An item of a list: give it a key when the list can change, so that React follows each item. */\nexport type Keyed<T> = T & { key?: Key };\n`;
  const components = all.map((component) => `${componentType(component)}\n${componentFunction(component)}`);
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
