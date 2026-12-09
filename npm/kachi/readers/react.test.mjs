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
  slots: [],
  content: "none",
  contentDoc: "",
  ...fields,
});

// a slot of a component, filled by a part: a component nested in it, with no name
const slot = (name, optional, multiple, part = {}) => {
  const { name: _, ...fields } = component({ element: "div", ...part });
  return { name, optional, multiple, line: 1, component: fields };
};

// what is written for these components, without the header of the file: the imports, then the handlers
function written(...components) {
  const out = react({ version: 1, tokens: [], components });
  // the first function to end is the one that picks the handlers
  return out.slice(out.indexOf("\n}\n\n") + 4);
}

test("writes the header and no import for no component", () => {
  assert.equal(react({ version: 1, tokens: [], components: [] }), "// Written by kachi from the design system: do not edit.\n");
});

test("imports only what the components use", () => {
  const header = (fields) => react({ version: 1, tokens: [], components: [component(fields)] }).split("\n\n")[0];
  // the handlers of an element are always written: they read React's props for it
  assert.match(header({}), /import type \{ ComponentProps, JSX, ReactElement \} from "react";$/);
  assert.match(header({ content: "any" }), /import type \{ ComponentProps, JSX, ReactElement, ReactNode \} from "react";$/);
});

test("writes what picks the handlers of an element, once", () => {
  const out = react({ version: 1, tokens: [], components: [component({}), component({ name: "Badge", element: "span" })] });
  assert.equal(out.match(/^export type Handlers</gm).length, 1);
  assert.equal(out.match(/^function handlers\(/gm).length, 1);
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
export type CardProps = Handlers<"section"> & {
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
    { ...handlers(props), "data-component": "Card", role: "group", "data-tone": props.tone, "data-size": props.size, "data-full-width": props.fullWidth ? "" : undefined, id: props.id satisfies ComponentProps<"section">["id"], "aria-label": props["aria-label"] satisfies ComponentProps<"section">["aria-label"], loading: props.loading satisfies ComponentProps<"section">["loading"], htmlFor: props.for satisfies ComponentProps<"section">["htmlFor"], rows: props.rows satisfies ComponentProps<"section">["rows"] },
  );
}
`,
  );
});

test("gives every element the handlers of the view: a component, and each of its parts", () => {
  const cell = slot("cells", false, true, { element: "td", content: "any" });
  const out = written(component({ name: "Button", element: "button", slots: [slot("label", true, false, { element: "span" }), cell] }));
  assert.match(out, /^export type ButtonProps = Handlers<"button"> & \{\n  label\?: Handlers<"span">;\n  cells: readonly Keyed<Handlers<"td"> & \{ children: ReactNode \}>\[\];\n\};$/m);
  assert.match(out, /    \{ \.\.\.handlers\(props\), "data-component": "Button" \},\n/);
  assert.match(out, /    props\.label && createElement\("span", \{ \.\.\.handlers\(props\.label\), "data-slot": "label" \}\),\n/);
  assert.match(out, /createElement\("td", \{ \.\.\.handlers\(item\), "data-slot": "cells", key: item\.key \?\? index \}, item\.children\)/);
});

test("writes a value as a custom property in the style", () => {
  const values = [
    { name: "progress", property: "--progress", optional: false, type: "number", doc: "How far.", line: 3 },
    { name: "maxWidth", property: "--max-width", optional: true, type: "number", doc: "", line: 4 },
  ];
  const out = react({ version: 1, tokens: [], components: [component({ values })] });
  assert.match(out, /import type \{ ComponentProps, CSSProperties, JSX, ReactElement \} from "react";/);
  assert.match(out, /  \/\*\* How far\. \*\/\n  progress: number;\n  maxWidth\?: number;\n/);
  assert.match(out, /\{ \.\.\.handlers\(props\), "data-component": "Card", style: \{ "--progress": props\.progress, "--max-width": props\.maxWidth \} as CSSProperties \},/);
});

test("imports Key only when a slot takes several", () => {
  const header = (multiple) => react({ version: 1, tokens: [], components: [component({ slots: [slot("body", false, multiple)] })] });
  assert.match(header(true), /import type \{ ComponentProps, JSX, Key, ReactElement \} from "react";/);
  assert.doesNotMatch(header(false), /Key/);
});

test("imports what the parts use, however deep", () => {
  const cell = slot("cells", false, true, { element: "td", content: "any" });
  const row = slot("row", false, false, { element: "tr", slots: [cell] });
  const out = react({ version: 1, tokens: [], components: [component({ slots: [row] })] });
  assert.match(out, /import type \{ ComponentProps, JSX, Key, ReactElement, ReactNode \} from "react";/);
});

test("refuses a prop React keeps for itself, where it is declared", () => {
  const attr = { name: "key", optional: false, type: "string", doc: "", line: 5 };
  assert.throws(() => written(component({ attrs: [attr] })), /^Error: components\/Card\.css:5: key is a prop React keeps for itself; rename it$/);
  const flag = { name: "ref", attribute: "data-ref", doc: "", line: 3 };
  assert.throws(() => written(component({ flags: [flag] })), /components\/Card\.css:3: ref is a prop React keeps/);
});

test("refuses a prop named as a handler: the function would give it to the element", () => {
  const flag = { name: "onTop", attribute: "data-on-top", doc: "", line: 4 };
  assert.throws(() => written(component({ flags: [flag] })), /^Error: components\/Card\.css:4: onTop is named as React names a handler \(on and a capital\); rename it$/);
  // on and a small letter is a name like another
  assert.doesNotThrow(() => written(component({ flags: [{ name: "online", attribute: "data-online", doc: "", line: 4 }] })));
});

test("writes a slot as the props of its part, written by the host", () => {
  // the same part in four slots, to compare how many each takes
  const part = { content: "text" };
  const out = written(component({ slots: [slot("one", false, false, part), slot("maybe", true, false, part), slot("some", false, true, part), slot("any", true, true, part)] }));
  assert.equal(
    out,
    `/** An item of a list: give it a key when the list can change, so that React follows each item. */
export type Keyed<T> = T & { key?: Key };

export type CardProps = Handlers<"section"> & {
  one: Handlers<"div"> & { children: string };
  maybe?: Handlers<"div"> & { children: string };
  some: readonly Keyed<Handlers<"div"> & { children: string }>[];
  any?: readonly Keyed<Handlers<"div"> & { children: string }>[];
};

export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { ...handlers(props), "data-component": "Card" },
    createElement("div", { ...handlers(props.one), "data-slot": "one" }, props.one.children),
    props.maybe && createElement("div", { ...handlers(props.maybe), "data-slot": "maybe" }, props.maybe.children),
    props.some.map((item, index) => createElement("div", { ...handlers(item), "data-slot": "some", key: item.key ?? index }, item.children)),
    props.any?.map((item, index) => createElement("div", { ...handlers(item), "data-slot": "any", key: item.key ?? index }, item.children)),
  );
}
`,
  );
});

test("writes a part in its host: its props in the type, its element in the function", () => {
  const cell = slot("cells", false, true, { element: "td", content: "any", description: "A cell.", attrs: [{ name: "colspan", optional: true, type: "number", doc: "", line: 3 }] });
  const rows = slot("rows", true, true, { element: "tr", slots: [cell], flags: [{ name: "selected", attribute: "data-selected", doc: "Picked.", line: 2 }] });
  const rule = slot("rule", false, false, { element: "hr" });
  const body = slot("body", false, false, { element: "tbody", slots: [rows, rule] });
  const out = written(component({ name: "Table", element: "table", slots: [body] }), component({ name: "Badge", element: "span" }));
  // a type and a function per component of a file, none for a part: a part has no name
  assert.deepEqual(out.match(/^(export )?function \w+/gm), ["export function Table", "export function Badge"]);
  assert.deepEqual(out.match(/^export type \w+Props/gm), ["export type TableProps", "export type BadgeProps"]);
  // the props of a part are written where its slot is; what the part's comment says is the doc of the slot
  assert.ok(
    out.includes(`export type TableProps = Handlers<"table"> & {
  body: Handlers<"tbody"> & {
    rows?: readonly Keyed<Handlers<"tr"> & {
      /** Picked. */
      selected?: boolean;
      /** A cell. */
      cells: readonly Keyed<Handlers<"td"> & {
        colspan?: number;
        children: ReactNode;
      }>[];
    }>[];
    rule: Handlers<"hr">;
  };
};

export function Table(props: TableProps): ReactElement {
  return createElement(
    "table",
    { ...handlers(props), "data-component": "Table" },
    createElement(
      "tbody",
      { ...handlers(props.body), "data-slot": "body" },
      props.body.rows?.map((item, index) => createElement(
        "tr",
        { ...handlers(item), "data-slot": "rows", key: item.key ?? index, "data-selected": item.selected ? "" : undefined },
        item.cells.map((item2, index2) => createElement("td", { ...handlers(item2), "data-slot": "cells", key: item2.key ?? index2, colSpan: item2.colspan satisfies ComponentProps<"td">["colSpan"] }, item2.children)),
      )),
      createElement("hr", { ...handlers(props.body.rule), "data-slot": "rule" }),
    ),
  );
}
`),
    out,
  );
});

test("writes the content as children", () => {
  const any = written(component({ content: "any", contentDoc: "What it shows." }));
  assert.match(any, /  \/\*\* What it shows\. \*\/\n  children: ReactNode;\n/);
  assert.match(any, /    \{ \.\.\.handlers\(props\), "data-component": "Card" \},\n    props\.children,\n/);
  assert.match(written(component({ content: "text" })), /  children: string;\n/);
  assert.doesNotMatch(written(component({})), /children/);
});

test("writes a component with nothing of its own: the handlers are its props", () => {
  const out = written(component({}));
  assert.match(out, /^export type CardProps = Handlers<"section">;$/m);
  assert.match(out, /export function Card\(props: CardProps\): ReactElement \{/);
});

test("writes a fixed attribute with no value as true, checked against React's type", () => {
  const out = written(component({ element: "input", fixed: [{ name: "readonly", value: null }] }));
  assert.match(out, /\{ \.\.\.handlers\(props\), "data-component": "Card", readOnly: true satisfies ComponentProps<"input">\["readOnly"\] \}/);
});

test("keeps a doc comment closed", () => {
  assert.match(written(component({ description: "Ends */ early." })), /^\/\*\* Ends \*\\\/ early\. \*\/\n/);
});

test("refuses a version it does not understand", () => {
  assert.throws(() => react({ version: 2, tokens: [], components: [] }), /version 1 of kachi's JSON, not version 2/);
});
