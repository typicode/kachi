import assert from "node:assert/strict";
import { test } from "node:test";

import { reactTypes } from "./react-types.mjs";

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
  slots: [],
  content: "none",
  contentDoc: "",
  hosts: [],
  ...fields,
});

// the types of these components, without the header of the file
function types(...components) {
  const out = reactTypes({ version: 1, tokens: [], components });
  return out.slice(out.indexOf("\n\n") + 2);
}

test("writes the header and nothing else for no component", () => {
  assert.equal(
    reactTypes({ version: 1, tokens: [], components: [] }),
    '// Written by kachi from the design system: do not edit.\nimport type { ReactElement, ReactNode } from "react";\n',
  );
});

test("writes variants, flags and attributes as fields", () => {
  const out = types(
    component({
      description: "A card.",
      variants: [
        { name: "tone", optional: false, values: ["info", "danger"], doc: "The severity.", line: 3 },
        { name: "size", optional: true, values: ["sm"], doc: "", line: 4 },
      ],
      flags: [{ name: "strong", doc: "", line: 5 }],
      attrs: [
        { name: "id", optional: false, type: "string", doc: "", line: 6 },
        { name: "aria-label", optional: true, type: "string", doc: "", line: 7 },
        { name: "loading", optional: true, type: "lazy|eager", doc: "", line: 8 },
        { name: "rows", optional: false, type: "number", doc: "", line: 9 },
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
  strong?: boolean;
  id: string;
  "aria-label"?: string;
  loading?: "lazy" | "eager";
  rows: number;
};
export declare function Card(props: CardProps): ReactElement;
`,
  );
});

test("writes a slot as the props of its component", () => {
  const slot = (name, optional, multiple) => ({ name, optional, component: "CardBody", multiple, doc: "", line: 1 });
  const out = types(component({ slots: [slot("one", false, false), slot("maybe", true, false), slot("some", false, true), slot("any", true, true)] }));
  assert.equal(
    out,
    `export type CardProps = {
  one: CardBodyProps;
  maybe?: CardBodyProps;
  some: readonly [CardBodyProps, ...CardBodyProps[]];
  any?: readonly CardBodyProps[];
};
export declare function Card(props: CardProps): ReactElement;
`,
  );
});

test("writes the content as children", () => {
  assert.match(types(component({ content: "any", contentDoc: "What it shows." })), /  \/\*\* What it shows\. \*\/\n  children: ReactNode;\n/);
  assert.match(types(component({ content: "text" })), /  children: string;\n/);
  assert.doesNotMatch(types(component({})), /children/);
});

test("writes no function for a component with hosts", () => {
  assert.equal(types(component({ name: "CardBody", hosts: ["Card"] })), "export type CardBodyProps = {\n};\n");
});

test("keeps a doc comment closed", () => {
  assert.match(types(component({ description: "Ends */ early." })), /^\/\*\* Ends \*\\\/ early\. \*\/\n/);
});

test("refuses a version it does not understand", () => {
  assert.throws(() => reactTypes({ version: 2, tokens: [], components: [] }), /version 1 of kachi's JSON, not version 2/);
});
