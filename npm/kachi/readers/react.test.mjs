import assert from "node:assert/strict";
import { test } from "node:test";

import { react } from "./react.mjs";

// a component as kachi writes it, with only the fields a test changes
const component = (fields) => ({
  name: "Card",
  file: "components/Card.css",
  element: "section",
  fixed: [],
  description: "",
  variants: [],
  flags: [],
  attrs: [],
  values: [],
  events: [],
  slots: [],
  content: "none",
  contentDoc: "",
  ...fields,
});

// a slot of a component, filled by a part: a component nested in it
const slot = (name, optional, multiple, part = {}) => ({
  name,
  optional,
  multiple,
  doc: "",
  line: 1,
  component: component({ name: "CardBody", element: "div", ...part }),
});

// what is written for these components, without the header of the file
function written(...components) {
  const out = react({ version: 1, tokens: [], components });
  return out.slice(out.indexOf("\n\n") + 2);
}

test("writes the header and no import for no component", () => {
  assert.equal(react({ version: 1, tokens: [], components: [] }), "// Written by kachi from the design system: do not edit.\n");
});

test("imports only what the components use", () => {
  const header = (fields) => react({ version: 1, tokens: [], components: [component(fields)] }).split("\n\n")[0];
  assert.match(header({}), /import type \{ ReactElement \} from "react";$/);
  assert.match(header({ content: "any" }), /import type \{ ReactElement, ReactNode \} from "react";$/);
  // an attribute is checked against React's type for the element
  const attrs = [{ name: "id", optional: false, type: "string", doc: "", line: 3 }];
  assert.match(header({ attrs }), /import type \{ ComponentProps, ReactElement \} from "react";$/);
  // so is a fixed attribute with no value
  assert.match(header({ fixed: [{ name: "multiple", value: null }] }), /import type \{ ComponentProps, ReactElement \} from "react";$/);
  assert.match(header({ fixed: [{ name: "role", value: "group" }] }), /import type \{ ReactElement \} from "react";$/);
});

test("writes variants, flags and attributes as fields and as attributes", () => {
  const out = written(
    component({
      description: "A card.",
      fixed: [{ name: "role", value: "group" }],
      variants: [
        { name: "tone", attribute: "data-tone", optional: false, values: ["info", "danger"], doc: "The severity.", line: 3 },
        { name: "size", attribute: "data-size", optional: true, values: ["sm"], doc: "", line: 4 },
      ],
      flags: [{ name: "fullWidth", attribute: "data-full-width", doc: "", line: 5 }],
      attrs: [
        { name: "id", optional: false, type: "string", doc: "", line: 6 },
        { name: "aria-label", optional: true, type: "string", doc: "", line: 7 },
        { name: "loading", optional: true, type: "lazy|eager", doc: "", line: 8 },
        { name: "for", optional: false, type: "string", doc: "", line: 9 },
        { name: "rows", optional: false, type: "number", doc: "", line: 10 },
      ],
    }),
  );
  assert.equal(
    out,
    `/** A card. */
export type CardProps = {
  /** The severity. */
  tone: "info" | "danger";
  size?: "sm";
  fullWidth?: boolean;
  id: string;
  "aria-label"?: string;
  loading?: "lazy" | "eager";
  for: string;
  rows: number;
};

/** A card. */
export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { "data-component": "Card", role: "group", "data-tone": props.tone, "data-size": props.size, "data-full-width": props.fullWidth ? "" : undefined, id: props.id satisfies ComponentProps<"section">["id"], "aria-label": props["aria-label"] satisfies ComponentProps<"section">["aria-label"], loading: props.loading satisfies ComponentProps<"section">["loading"], htmlFor: props.for satisfies ComponentProps<"section">["htmlFor"], rows: props.rows satisfies ComponentProps<"section">["rows"] },
  );
}
`,
  );
});

test("writes an event as a handler, typed for the element", () => {
  const out = react({
    version: 1,
    tokens: [],
    components: [component({ name: "Button", element: "button", events: [{ name: "click", doc: "When pressed.", line: 3 }, { name: "keydown", doc: "", line: 4 }] })],
  });
  assert.match(out, /import type \{ ComponentProps, ReactElement \} from "react";/);
  assert.match(out, /  \/\*\* When pressed\. \*\/\n  onClick\?: ComponentProps<"button">\["onClick"\];\n  onKeyDown\?: ComponentProps<"button">\["onKeyDown"\];\n/);
  assert.match(out, /\{ "data-component": "Button", onClick: props\.onClick, onKeyDown: props\.onKeyDown \},/);
});

test("writes a value as a custom property in the style", () => {
  const values = [
    { name: "progress", property: "--progress", optional: false, type: "number", doc: "How far.", line: 3 },
    { name: "maxWidth", property: "--max-width", optional: true, type: "number", doc: "", line: 4 },
  ];
  const out = react({ version: 1, tokens: [], components: [component({ values })] });
  assert.match(out, /import type \{ CSSProperties, ReactElement \} from "react";/);
  assert.match(out, /  \/\*\* How far\. \*\/\n  progress: number;\n  maxWidth\?: number;\n/);
  assert.match(out, /\{ "data-component": "Card", style: \{ "--progress": props\.progress, "--max-width": props\.maxWidth \} as CSSProperties \},/);
});

test("imports Key only when a slot takes several", () => {
  const header = (multiple) => react({ version: 1, tokens: [], components: [component({ slots: [slot("body", false, multiple)] })] });
  assert.match(header(true), /import type \{ Key, ReactElement \} from "react";/);
  assert.doesNotMatch(header(false), /Key/);
});

test("imports what the parts use, however deep", () => {
  const cell = slot("cells", false, true, { name: "TableCell", element: "td", content: "any" });
  const row = slot("row", false, false, { name: "TableRow", element: "tr", slots: [cell] });
  const out = react({ version: 1, tokens: [], components: [component({ slots: [row] })] });
  assert.match(out, /import type \{ Key, ReactElement, ReactNode \} from "react";/);
});

test("refuses an event it does not know", () => {
  const model = { version: 1, tokens: [], components: [component({ events: [{ name: "hover", doc: "", line: 3 }] })] };
  assert.throws(() => react(model), /does not know the event hover/);
});

test("refuses a prop React keeps for itself, where it is declared", () => {
  const attr = { name: "key", optional: false, type: "string", doc: "", line: 5 };
  assert.throws(() => written(component({ attrs: [attr] })), /^Error: components\/Card\.css:5: key is a prop React keeps for itself; rename it$/);
  const flag = { name: "ref", attribute: "data-ref", doc: "", line: 3 };
  assert.throws(() => written(component({ flags: [flag] })), /components\/Card\.css:3: ref is a prop React keeps/);
});

test("writes a slot as the props of its part, rendered by the host", () => {
  // one part per slot in a design system: the same one four times here, to compare the four signs
  const out = written(component({ slots: [slot("one", false, false), slot("maybe", true, false), slot("some", false, true), slot("any", true, true)] }));
  assert.equal(
    out.slice(0, out.indexOf("export type CardBodyProps")),
    `/** An item of a list: give it a key when the list can change, so that React follows each item. */
export type Keyed<T> = T & { key?: Key };

export type CardProps = {
  one: CardBodyProps;
  maybe?: CardBodyProps;
  some: readonly [Keyed<CardBodyProps>, ...Keyed<CardBodyProps>[]];
  any?: readonly Keyed<CardBodyProps>[];
};

export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { "data-component": "Card" },
    createElement(CardBody, props.one),
    props.maybe && createElement(CardBody, props.maybe),
    props.some.map((item, index) => createElement(CardBody, { ...item, key: item.key ?? index })),
    props.any?.map((item, index) => createElement(CardBody, { ...item, key: item.key ?? index })),
  );
}

`,
  );
});

test("writes a part after its host, and does not export its function", () => {
  const cell = slot("cells", false, true, { name: "TableCell", element: "td", content: "any", description: "A cell." });
  const row = slot("row", false, false, { name: "TableRow", element: "tr", slots: [cell] });
  const out = written(component({ name: "Table", element: "table", slots: [row] }), component({ name: "Badge", element: "span" }));
  // each host, then its parts, before the next component of the design system
  assert.deepEqual(out.match(/^(export )?function \w+/gm), ["export function Table", "function TableRow", "function TableCell", "export function Badge"]);
  // the props of a part are a type the view writes: exported
  assert.match(out, /\n\/\*\* A cell\. \*\/\nexport type TableCellProps = \{\n  children: ReactNode;\n\};\n\nfunction TableCell\(props: TableCellProps\): ReactElement \{/);
  assert.match(out, /\n    createElement\(TableRow, props\.row\),\n/);
});

test("writes the content as children", () => {
  const any = written(component({ content: "any", contentDoc: "What it shows." }));
  assert.match(any, /  \/\*\* What it shows\. \*\/\n  children: ReactNode;\n/);
  assert.match(any, /    \{ "data-component": "Card" \},\n    props\.children,\n/);
  assert.match(written(component({ content: "text" })), /  children: string;\n/);
  assert.doesNotMatch(written(component({})), /children/);
});

test("writes no parameter when nothing is read from the props", () => {
  assert.match(written(component({})), /export function Card\(\): ReactElement \{/);
  // not even with a name or a fixed attribute that holds the word
  const out = written(component({ name: "Mapprops", fixed: [{ name: "role", value: "props" }] }));
  assert.match(out, /export function Mapprops\(\): ReactElement \{/);
});

test("writes a fixed attribute with no value as true, checked against React's type", () => {
  const out = written(component({ element: "input", fixed: [{ name: "readonly", value: null }] }));
  assert.match(out, /\{ "data-component": "Card", readOnly: true satisfies ComponentProps<"input">\["readOnly"\] \}/);
});

test("keeps a doc comment closed", () => {
  assert.match(written(component({ description: "Ends */ early." })), /^\/\*\* Ends \*\\\/ early\. \*\/\n/);
});

test("refuses a version it does not understand", () => {
  assert.throws(() => react({ version: 2, tokens: [], components: [] }), /version 1 of kachi's JSON, not version 2/);
});
