import assert from "node:assert/strict";
import { test } from "node:test";

import { react } from "./react.mjs";

// a component as kachi writes it, with only the fields a test changes
const component = (fields) => ({
  name: "card",
  file: "components/card.css",
  element: "section",
  fixed: [],
  description: "",
  attrs: [],
  vars: [],
  slots: [],
  content: "none",
  contentDoc: "",
  ...fields,
});

// an attribute as kachi writes it: a boolean is always optional
const attr = (name, type, fields = {}) => ({ name, optional: type === "boolean", type, doc: "", line: 1, ...fields });

// a slot of a component, filled by a part: a component nested in it, with no name
// arity: how many of the part: one, optional or multiple
const slot = (name, arity, part = {}) => {
  const { name: _, ...fields } = component({ element: "div", ...part });
  return { name, arity, line: 1, component: fields };
};

// what is written for these components, without the header of the file: the imports, then the handlers
function written(...components) {
  const out = react({ version: 1, tokens: [], components });
  // the type of the undeclared aria-* is the last thing written before what these components need
  const aria = out.indexOf("export type UndeclaredAria");
  return out.slice(out.indexOf("\n\n", aria) + 2);
}

test("writes the header and no import for no component", () => {
  assert.equal(react({ version: 1, tokens: [], components: [] }), "// Written by kachi from the design system: do not edit.\n");
});

test("imports only what the components use", () => {
  const header = (fields) => react({ version: 1, tokens: [], components: [component(fields)] }).split("\n\n")[0];
  // the handlers of an element are always written: they read React's props for it
  assert.match(header({}), /import type \{ AriaAttributes, ComponentProps, JSX, ReactElement \} from "react";$/);
  assert.match(header({ content: "any" }), /import type \{ AriaAttributes, ComponentProps, JSX, ReactElement, ReactNode \} from "react";$/);
});

test("writes what picks the handlers of an element, once", () => {
  const out = react({ version: 1, tokens: [], components: [component({}), component({ name: "badge", element: "span" })] });
  assert.equal(out.match(/^export type Handlers</gm).length, 1);
  assert.equal(out.match(/^function handlers\(/gm).length, 1);
});

test("writes attributes as fields and as attributes, in the order they are declared", () => {
  const out = written(
    component({
      description: "A card.",
      fixed: [{ name: "role", value: "group" }],
      attrs: [
        attr("data-tone", "info|danger", { doc: "The severity." }),
        attr("data-size", "sm|lg", { optional: true }),
        attr("data-full-width", "boolean"),
        attr("id", "string"),
        attr("aria-label", "string", { optional: true }),
        attr("loading", "lazy|eager", { optional: true }),
        attr("for", "string"),
        attr("rows", "number"),
        attr("hidden", "boolean"),
      ],
    }),
  );
  assert.equal(
    out,
    `/** A card. */
export type CardProps = Handlers<"section"> & UndeclaredAria<"aria-label"> & {
  /** The severity. */
  tone: "info" | "danger";
  size?: "sm" | "lg";
  fullWidth?: boolean;
  id: string;
  "aria-label"?: string;
  loading?: "lazy" | "eager";
  for: string;
  rows: number;
  hidden?: boolean;
};

/** A card. */
export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { ...handlers(props), "data-component": "card", role: "group", "data-tone": props.tone, "data-size": props.size, "data-full-width": props.fullWidth ? "" : undefined, id: props.id satisfies ComponentProps<"section">["id"], "aria-label": props["aria-label"] satisfies ComponentProps<"section">["aria-label"], loading: props.loading satisfies ComponentProps<"section">["loading"], htmlFor: props.for satisfies ComponentProps<"section">["htmlFor"], rows: props.rows satisfies ComponentProps<"section">["rows"], hidden: props.hidden satisfies ComponentProps<"section">["hidden"] },
  );
}
`,
  );
});

test("gives every element the handlers of the view: a component, and each of its parts", () => {
  const cell = slot("cells", "multiple", { element: "td", content: "any" });
  const out = written(component({ name: "button", element: "button", slots: [slot("label", "optional", { element: "span" }), cell] }));
  assert.match(out, /^export type ButtonProps = Handlers<"button"> & UndeclaredAria & \{\n  label\?: Handlers<"span"> & UndeclaredAria;\n  cells: readonly Keyed<Handlers<"td"> & UndeclaredAria & \{ children: ReactNode \}>\[\];\n\};$/m);
  assert.match(out, /    \{ \.\.\.handlers\(props\), "data-component": "button" \},\n/);
  assert.match(out, /    props\.label && createElement\("span", \{ \.\.\.handlers\(props\.label\), "data-slot": "label" \}\),\n/);
  assert.match(out, /createElement\("td", \{ \.\.\.handlers\(item\), "data-slot": "cells", key: item\.key \?\? index \}, item\.children\)/);
});

test("refuses the aria-* a component does not declare, and a part's own", () => {
  const item = slot("items", "one", { attrs: [attr("aria-label", "string"), attr("aria-current", "true|false")] });
  const out = written(component({ attrs: [attr("aria-hidden", "true|false")], fixed: [{ name: "aria-live", value: "off" }], slots: [item] }));
  assert.match(out, /^export type CardProps = Handlers<"section"> & UndeclaredAria<"aria-hidden"> & \{$/m);
  assert.match(out, /  items: Handlers<"div"> & UndeclaredAria<"aria-label" \| "aria-current"> & \{\n/);
});

test("writes a var as a custom property in the style", () => {
  const vars = [
    { name: "--progress", optional: false, type: "number", doc: "How far.", line: 3 },
    { name: "--max-width", optional: true, type: "number", doc: "", line: 4 },
  ];
  const out = react({ version: 1, tokens: [], components: [component({ vars })] });
  assert.match(out, /import type \{ AriaAttributes, ComponentProps, CSSProperties, JSX, ReactElement \} from "react";/);
  assert.match(out, /  \/\*\* How far\. \*\/\n  progress: number;\n  maxWidth\?: number;\n/);
  assert.match(out, /\{ \.\.\.handlers\(props\), "data-component": "card", style: \{ "--progress": props\.progress, "--max-width": props\.maxWidth \} as CSSProperties \},/);
});

test("imports Key only when a slot takes several", () => {
  const header = (arity) => react({ version: 1, tokens: [], components: [component({ slots: [slot("body", arity)] })] });
  assert.match(header("multiple"), /import type \{ AriaAttributes, ComponentProps, JSX, Key, ReactElement \} from "react";/);
  assert.doesNotMatch(header("one"), /Key/);
});

test("imports what the parts use, however deep", () => {
  const cell = slot("cells", "multiple", { element: "td", content: "any" });
  const row = slot("row", "one", { element: "tr", slots: [cell] });
  const out = react({ version: 1, tokens: [], components: [component({ slots: [row] })] });
  assert.match(out, /import type \{ AriaAttributes, ComponentProps, JSX, Key, ReactElement, ReactNode \} from "react";/);
});

test("refuses a prop React keeps for itself, where it is declared", () => {
  assert.throws(() => written(component({ attrs: [attr("key", "string", { line: 5 })] })), /^Error: components\/card\.css:5: key is a prop React keeps for itself; rename it$/);
  // data-ref is the prop ref
  assert.throws(() => written(component({ attrs: [attr("data-ref", "boolean", { line: 3 })] })), /components\/card\.css:3: ref is a prop React keeps/);
});

test("refuses a prop named as a handler: the function would give it to the element", () => {
  // data-on-top is written onTop
  assert.throws(() => written(component({ attrs: [attr("data-on-top", "boolean", { line: 4 })] })), /^Error: components\/card\.css:4: onTop is named as React names a handler \(on and a capital\); rename it$/);
  // on and a small letter is a name like another
  assert.doesNotThrow(() => written(component({ attrs: [attr("data-online", "boolean")] })));
});

test("writes a name with hyphens in camelCase, and its slot as the design system names it", () => {
  const out = written(component({ slots: [slot("header-row", "optional", { content: "text" })] }));
  assert.match(out, /  headerRow\?: Handlers<"div"> & UndeclaredAria & \{ children: TextContent \};\n/);
  assert.match(out, /props\.headerRow && createElement\("div", \{ \.\.\.handlers\(props\.headerRow\), "data-slot": "header-row" \}, props\.headerRow\.children\)/);
});

test("refuses two props of the same name once written in camelCase", () => {
  const sizes = [attr("data-size-2", "boolean", { line: 3 }), attr("data-size2", "boolean", { line: 4 })];
  assert.throws(() => written(component({ attrs: sizes })), /^Error: components\/card\.css:4: size2 is the name of two props; rename one$/);
  // an attribute of the browser keeps its name: viewBox is the prop of data-view-box too
  const boxes = [attr("viewBox", "string", { line: 5 }), attr("data-view-box", "boolean", { line: 6 })];
  assert.throws(() => written(component({ attrs: boxes })), /card\.css:6: viewBox is the name of two props/);
  // three things for HTML, one prop here: data-title and title, an attribute and a slot, an attribute and a var
  const titles = [attr("data-title", "boolean", { line: 2 }), attr("title", "string", { line: 3 })];
  assert.throws(() => written(component({ attrs: titles })), /card\.css:3: title is the name of two props/);
  assert.throws(() => written(component({ attrs: [attr("title", "string")], slots: [{ ...slot("title", "one"), line: 9 }] })), /card\.css:9: title is the name of two props/);
  const progress = { name: "--progress", optional: false, type: "number", doc: "", line: 8 };
  assert.throws(() => written(component({ attrs: [attr("progress", "number")], vars: [progress] })), /card\.css:8: progress is the name of two props/);
  // children is the content
  const children = [attr("data-children", "a|b", { line: 7 })];
  assert.throws(() => written(component({ attrs: children, content: "any" })), /card\.css:7: children is the name of two props/);
});

test("writes a slot as the props of its part, written by the host", () => {
  // the same part in three slots, to compare how many each takes
  const part = { content: "text" };
  const out = written(component({ slots: [slot("one", "one", part), slot("maybe", "optional", part), slot("some", "multiple", part)] }));
  assert.equal(
    out,
    `/** Text: a string, a number, or both, as in {count} late. */
export type TextContent = string | number | readonly (string | number)[];

/** An item of a list: give it a key when the list can change, so that React follows each item. */
export type Keyed<T> = T & { key?: Key };

export type CardProps = Handlers<"section"> & UndeclaredAria & {
  one: Handlers<"div"> & UndeclaredAria & { children: TextContent };
  maybe?: Handlers<"div"> & UndeclaredAria & { children: TextContent };
  some: readonly Keyed<Handlers<"div"> & UndeclaredAria & { children: TextContent }>[];
};

export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { ...handlers(props), "data-component": "card" },
    createElement("div", { ...handlers(props.one), "data-slot": "one" }, props.one.children),
    props.maybe && createElement("div", { ...handlers(props.maybe), "data-slot": "maybe" }, props.maybe.children),
    props.some.map((item, index) => createElement("div", { ...handlers(item), "data-slot": "some", key: item.key ?? index }, item.children)),
  );
}
`,
  );
});

test("writes a part in its host: its props in the type, its element in the function", () => {
  const cell = slot("cells", "multiple", { element: "td", content: "any", description: "A cell.", attrs: [attr("colspan", "number", { optional: true })] });
  const rows = slot("rows", "multiple", { element: "tr", slots: [cell], attrs: [attr("data-selected", "boolean", { doc: "Picked." })] });
  const rule = slot("rule", "one", { element: "hr" });
  const body = slot("body", "one", { element: "tbody", slots: [rows, rule] });
  const out = written(component({ name: "table", element: "table", slots: [body] }), component({ name: "badge", element: "span" }));
  // a type and a function per component of a file, none for a part: a part has no name
  assert.deepEqual(out.match(/^(export )?function \w+/gm), ["export function Table", "export function Badge"]);
  assert.deepEqual(out.match(/^export type \w+Props/gm), ["export type TableProps", "export type BadgeProps"]);
  // the props of a part are written where its slot is; what the part's comment says is the doc of the slot
  assert.ok(
    out.includes(`export type TableProps = Handlers<"table"> & UndeclaredAria & {
  body: Handlers<"tbody"> & UndeclaredAria & {
    rows: readonly Keyed<Handlers<"tr"> & UndeclaredAria & {
      /** Picked. */
      selected?: boolean;
      /** A cell. */
      cells: readonly Keyed<Handlers<"td"> & UndeclaredAria & {
        colspan?: number;
        children: ReactNode;
      }>[];
    }>[];
    rule: Handlers<"hr"> & UndeclaredAria;
  };
};

export function Table(props: TableProps): ReactElement {
  return createElement(
    "table",
    { ...handlers(props), "data-component": "table" },
    createElement(
      "tbody",
      { ...handlers(props.body), "data-slot": "body" },
      props.body.rows.map((item, index) => createElement(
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

test("writes the type of a text once, and only when a component takes one", () => {
  const out = (content) => react({ version: 1, tokens: [], components: [component({ content }), component({ name: "badge", content })] });
  assert.equal(out("text").match(/^export type TextContent = /gm).length, 1);
  assert.doesNotMatch(out("any"), /TextContent/);
});

test("writes the content as children", () => {
  const any = written(component({ content: "any", contentDoc: "What it shows." }));
  assert.match(any, /  \/\*\* What it shows\. \*\/\n  children: ReactNode;\n/);
  assert.match(any, /    \{ \.\.\.handlers\(props\), "data-component": "card" \},\n    props\.children,\n/);
  assert.match(written(component({ content: "text" })), /  children: TextContent;\n/);
  assert.doesNotMatch(written(component({})), /children/);
});

test("writes a component with nothing of its own: the handlers are its props", () => {
  const out = written(component({}));
  assert.match(out, /^export type CardProps = Handlers<"section"> & UndeclaredAria;$/m);
  assert.match(out, /export function Card\(props: CardProps\): ReactElement \{/);
});

test("writes a fixed attribute with no value as true, checked against React's type", () => {
  const out = written(component({ element: "input", fixed: [{ name: "readonly", value: null }] }));
  assert.match(out, /\{ \.\.\.handlers\(props\), "data-component": "card", readOnly: true satisfies ComponentProps<"input">\["readOnly"\] \}/);
});

test("writes a set of true and false as a boolean: React writes the value itself", () => {
  const attrs = [attr("aria-selected", "true|false"), attr("data-open", "false|true", { optional: true }), attr("aria-current", "true|false|page")];
  const out = written(component({ attrs }));
  assert.match(out, /  "aria-selected": boolean;\n  open\?: boolean;\n  "aria-current": "true" \| "false" \| "page";\n/);
  // given as it is: no "" for true, as a boolean attribute has
  assert.match(out, /"aria-selected": props\["aria-selected"\] satisfies ComponentProps<"section">\["aria-selected"\], "data-open": props\.open, /);
});

test("gives a select and a textarea their value, with nothing declared", () => {
  const option = slot("options", "multiple", { element: "option", content: "text" });
  const out = written(component({ name: "select", element: "select", slots: [option] }), component({ name: "note", element: "textarea" }));
  assert.match(out, /^export type Value<E extends "select" \| "textarea"> = Pick<ComponentProps<E>, "value" \| "defaultValue">;$/m);
  assert.match(out, /^export type SelectProps = Handlers<"select"> & Value<"select"> & UndeclaredAria & \{$/m);
  assert.match(out, /^export type NoteProps = Handlers<"textarea"> & Value<"textarea"> & UndeclaredAria;$/m);
  assert.match(out, /    \{ \.\.\.handlers\(props\), "data-component": "select", value: props\.value, defaultValue: props\.defaultValue \},\n/);
  // another element has no such type
  assert.doesNotMatch(written(component({ element: "input" })), /Value</);
  // declared, it would be there twice: and HTML has no such attribute
  const value = [attr("value", "string", { line: 4 })];
  assert.throws(() => written(component({ element: "select", attrs: value })), /^Error: components\/card\.css:4: value is a prop every select takes from React, with nothing to declare; remove the line$/);
  assert.doesNotThrow(() => written(component({ element: "input", attrs: value })));
});

test("names a component as React does: date-picker is DatePicker", () => {
  const out = written(component({ name: "date-picker", element: "input" }));
  assert.match(out, /^export type DatePickerProps = Handlers<"input"> & UndeclaredAria;$/m);
  assert.match(out, /^export function DatePicker\(props: DatePickerProps\): ReactElement \{$/m);
  // the HTML keeps the name of the design system
  assert.match(out, /"data-component": "date-picker"/);
  // two names for HTML, one here
  const twice = [component({ name: "col-2", file: "components/col-2.css" }), component({ name: "col2", file: "components/col2.css" })];
  assert.throws(() => written(...twice), /^Error: components\/col2\.css: Col2 is the name of two components, this one and components\/col-2\.css; rename one$/);
});

test("uses no global a component could be named after", () => {
  // object is Object here, date is Date: what the file writes itself must not need them
  const out = react({ version: 1, tokens: [], components: [component({ name: "object" }), component({ name: "date", file: "components/date.css" })] });
  assert.match(out, /^export function Object\(props: ObjectProps\): ReactElement \{$/m);
  assert.doesNotMatch(out, /\b(Object|Date|Array|Map|Set|JSON|String|Number)\./);
});

test("writes a text of several lines as a doc comment of several lines", () => {
  const out = written(component({ attrs: [attr("data-tone", "info|danger", { doc: "The kind of status.\n- info: a neutral fact\n- danger: a problem" })] }));
  assert.match(out, /^  \/\*\*\n   \* The kind of status\.\n   \* - info: a neutral fact\n   \* - danger: a problem\n   \*\/\n  tone: "info" \| "danger";\n/m);
});

test("keeps a doc comment closed", () => {
  assert.match(written(component({ description: "Ends */ early." })), /^\/\*\* Ends \*\\\/ early\. \*\/\n/);
});

test("refuses a version it does not understand", () => {
  assert.throws(() => react({ version: 2, tokens: [], components: [] }), /version 1 of kachi's JSON, not version 2/);
});
