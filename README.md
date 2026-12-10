<p align="center"><img src="https://raw.githubusercontent.com/typicode/kachi/main/logo.svg" width="232" alt="kachi"></p>

# kachi

A design system written in plain CSS, checked by a CLI.

Each component is one CSS file. A comment declares what it accepts, the CSS styles it:

```css
/**
 * A short status label.
 * @attr data-tone info|danger
 * @attr data-strong boolean
 */
span[data-component="badge"] {
  padding: var(--space-sm);
  &[data-tone="info"] { color: var(--color-info); }
  &[data-tone="danger"] { color: var(--color-danger); }
  &[data-strong] { font-weight: bold; }
}
```

A part is a component nested in the rule of its host. Its selector names the slot it fills:

```css
section[data-component="card"] {
  border: 1px solid var(--color-border);

  /**
   * @slot optional
   * @content text
   */
  & > h2[data-slot="header"] { … }

  /**
   * @slot multiple
   * @content
   */
  & > div[data-slot="bodies"] { … }
}
```

```html
<section data-component="card">
  <h2 data-slot="header">Invoice 42</h2>
  <div data-slot="bodies">Paid.</div>
</section>
```

Tokens are custom properties, each group saying which properties it is for:

```css
:root {
  color-scheme: light dark;

  /** @for padding, gap */
  --space-sm: 8px;
  /** @for color */
  --color-fg: light-dark(#1b1f24, #e8eae6);
}
```

The theme is the system's. A page forces one by setting `color-scheme` on its root:
`document.documentElement.style.colorScheme = "dark"`.

kachi reads both, reports what does not match, and writes one stylesheet for a page, and what it
understood as JSON, for other tools to generate code from.

## Usage

```
npm install kachi
```

It installs the `kachi` command, run by Node on any platform, and the readers below. Run it with
`npx kachi`, or from a script of `package.json`.

```
kachi check [dir]
kachi json [dir]
kachi css [dir]
```

`dir` holds `tokens.css`, `components/*.css`, and `base.css` if the design system styles the page.
Without it, the current directory.

## Tags

A `?` after a name makes it optional. Text about a tag goes after a hyphen:
`@attr data-strong boolean - Draws the eye.` The lines under a tag go on with its text: one per
value, for instance. The text before the first tag describes the component.

- `@attr data-tone info|danger`, `@attr data-strong boolean`, `@attr href? string`: an attribute, named
  as the HTML writes it. The type is `string`, `number`, `boolean` or a set of values.
- `boolean` is present or absent, as HTML means it (`data-strong`, `checked`, `open`), and takes no `?`.
  An attribute HTML writes `true` or `false` is a set: `@attr aria-selected true|false`.
- A `data-*` attribute is the component's own, there for the style: a set of values, or `boolean`.
  Any other attribute is the browser's.
- `@var --progress number`: a free value given to each instance, a custom property named as the CSS
  reads it and written on the element: `style="--progress: 40"`. `number` is the only type for now.
- `@slot one`, `@slot optional` or `@slot multiple`, in the comment of every part: its slot takes
  exactly one, can be left empty, or takes a list, that can be empty. One word, never two. Parts are
  rendered in the order they are written.
- `@content` (any content) or `@content text`. Not for a component with parts.

## Checks

- The CSS is well formed: nothing left open, nothing that is neither a declaration nor a rule. One such error per file;
  when `tokens.css` cannot be read, it is the only error: nothing can be checked without the tokens.
- A component's CSS is one rule, written `element[data-component="name"]`, with the name of its
  file. An attribute before `data-component` is fixed: `input[type="checkbox"][data-component="checkbox"]`,
  or with no value, `select[multiple][data-component="multi-select"]`.
  Only `@keyframes`, `@property` and `@font-face` go beside the rule.
- A rule nested in it is about the same element: `&[data-tone="info"]`, `&[data-strong]`,
  `&:not([data-tone])`, `&:hover`, `&::before`, several separated by commas. No class.
- Or it is a part, written `& > element[data-slot="name"]`: a component like the others, checked as
  one, with its doc comment right above it and parts of its own. It is declared in the rule itself,
  not in `&:hover { … }` or a `@media`. The name of a slot is its host's own: `header` can be a slot
  of `card` and of `dialog`.
- A part in a state of its host is written after it, the state before the `>`:
  `&[data-tone="danger"] > h2[data-slot="header"]`. The state is checked as the host's, what
  the rule holds as the part's. Nothing else reaches another element.
- The comment and the CSS agree: every attribute styled is an `@attr`, styled as its type allows.
  `&[data-tone="info"]` needs `@attr data-tone info|…`, `&[open]` needs `@attr open boolean`, and
  `&:not([data-tone])` needs `data-tone` to be optional. A `string` or a `number` has no value to style.
- A `data-*` attribute is styled: each of its values, or itself when it is `boolean`. An attribute of
  the browser (`href`) does not have to be.
- An attribute fixed in the selector is written once, is not also an `@attr`, is not styled in the
  rule (it is the same on every instance), and is no `data-*`: those are chosen by the view.
- A `@var --progress` is read by a `var(--progress)`, and its name is not a token's. `style` is kept
  for the vars: it is no `@attr`, and no fixed attribute.
- `tokens.css` holds `:root` with the tokens and `color-scheme`. Nothing else.
- Every token has a `@for` comment above it, and is declared once.
- `base.css` holds rules for `html` and `body`, with declarations only: the page. Anything else
  is a component.
- A `var(--x)` in a component or in `base.css` reads a token, in a property its `@for` lists: `--space-sm` goes in
  `padding`, not in `color`. No fallback value, and no custom property declared in a component
  (a `@property` beside the rule is one of its own).
- The values of a set are each written once, none empty, and there are two or more: with one value,
  an attribute is there or not, `boolean`.
- Every tag is known and complete, with nothing after it but ` - ` and its text; a typo gets a
  "did you mean".
- A name is written as HTML writes it, in lowercase with hyphens: `data-tone`, `aria-label`,
  `header-row` for a slot, and `--max-width` for a var, with the two hyphens of a custom property. An element and an attribute of the browser keep
  their capitals (`foreignObject`, `viewBox`). A component is named the same way: `date-picker`, in `components/date-picker.css`.
- An attribute, a var and a slot are each declared once. No `@attr` is `data-slot` or
  `data-component`: kachi reads them.
- A part has no name of its own, only the slot it fills: `header` of `card`.
- A component takes parts or free content, not both, and writes `@content` once at most.
- A part is written once, and says how many its slot takes. `@slot` is for a part only: the
  component of a file fills no slot.

## JSON

```json
{
  "version": 1,
  "tokens": [{ "name": "--space-sm", "value": "8px", "properties": ["padding", "gap"], "line": 3 }],
  "components": [{
    "name": "card", "file": "components/card.css", "element": "section", "fixed": [],
    "description": "A framed block of content.",
    "attrs": [
      { "name": "data-tone", "optional": false, "type": "info|danger", "doc": "The severity.", "line": 3 },
      { "name": "data-strong", "optional": true, "type": "boolean", "doc": "", "line": 4 },
      { "name": "id", "optional": true, "type": "string", "doc": "", "line": 5 }
    ],
    "vars": [{ "name": "--progress", "optional": false, "type": "number", "doc": "", "line": 6 }],
    "slots": [{ "name": "header", "arity": "optional", "line": 12, "component": { "element": "h2", … } }],
    "content": "none", "contentDoc": ""
  }]
}
```

`content` is `none`, `any` or `text`. `arity` is `one`, `optional` or `multiple`. A slot holds its part in `component`, with the fields of any
component and slots of its own. `fixed` holds the attributes written in the selector, as `{ "name": "type", "value": "checkbox" }`; `value` is `null` for an attribute with no value.

## CSS

```
kachi css design > design.css
```

The stylesheet a page loads: every file in one, in three layers, so that a component wins over
the base whatever the selectors weigh. Nothing is written when there is an error.

```css
@layer kachi.tokens, kachi.base, kachi.components;

@layer kachi.tokens {
  :root { --space-sm: 8px; }
}

@layer kachi.base {
  body { margin: 0; }
}

@layer kachi.components {
  span[data-component="badge"] { … }
}
```

## React

A reader of the JSON, in JavaScript, with no dependency. It writes one TypeScript file, the
props of each component and the function that renders it:

```
kachi json design | node node_modules/kachi/readers/react.mjs > design.ts
```

```ts
import { createElement } from "react";
import type { ComponentProps, JSX, Key, ReactElement, ReactNode } from "react";

export type Handlers<E extends keyof JSX.IntrinsicElements> = Pick<ComponentProps<E>, Extract<keyof ComponentProps<E>, `on${string}`>>;
export type Keyed<T> = T & { key?: Key };

/** A framed block of content. */
export type CardProps = Handlers<"section"> & {
  /** The severity. */
  tone: "info" | "danger";
  strong?: boolean;
  id?: string;
  header?: Handlers<"h2"> & { children: string };
  bodies: readonly Keyed<Handlers<"div"> & { children: ReactNode }>[];
};

export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { ...handlers(props), "data-component": "card", "data-tone": props.tone, "data-strong": props.strong ? "" : undefined, id: props.id satisfies ComponentProps<"section">["id"] },
    props.header && createElement("h2", { ...handlers(props.header), "data-slot": "header" }, props.header.children),
    props.bodies.map((item, index) => createElement("div", { ...handlers(item), "data-slot": "bodies", key: item.key ?? index }, item.children)),
  );
}
```

A slot takes the props of its part, and the host writes the part itself: a part has no type and no
function of its own. A slot that takes several is an array, which a `.map` can fill. A view imports the others and cannot write a component another way than the design system allows:

```tsx
import { Card } from "./design";

<Card tone="info" header={{ children: "Invoice 42" }} bodies={[{ children: "Paid." }]} />
```

```html
<section data-component="card" data-tone="info">
  <h2 data-slot="header">Invoice 42</h2>
  <div data-slot="bodies">Paid.</div>
</section>
```

An item of a slot that takes several can have a `key`, for a list that changes:
`rows: tickets.map((ticket) => ({ key: ticket.id, cells: […] }))`. Without it, its place is the key.

A component is named as React names one: `date-picker` is `DatePicker`. Two that get the same name
(`col-2` and `col2`) are refused.
A component and each of its parts take the handlers of their element (`onClick`, `onChange`), typed
as React types them: nothing to declare. A
`@var --progress number` is a `progress` prop, written as `style={{ "--progress": 40 }}`.
A `data-*` attribute is a prop without `data-`, in camelCase: `@attr data-full-width boolean` is
`fullWidth`. An attribute of the browser keeps its name (`"aria-label"`) and is written with
`satisfies`: tsc refuses `design.ts` when React does not take its type for
this attribute of the element (`@attr href number`, or `@attr href string` on a `div`).
A fixed attribute with no value is written `multiple: true`, with `satisfies` too: tsc refuses one that is not boolean (`img[alt]`).
A set of `true` and `false` is a `boolean` prop: `@attr aria-invalid? true|false` is given as
`aria-invalid={invalid}`, and React writes `"true"` or `"false"`.
A `select` and a `textarea` take `value` and `defaultValue` with nothing to declare: HTML writes their
value inside them (`selected` on an option, the text of a textarea), and React does it from the prop.
An `@attr value` on one of them is refused.
A var and a slot with hyphens are props in camelCase too: `--max-width` is `maxWidth`, the slot
`header-row` is `headerRow`.
A prop named `key` or `ref` is refused: React keeps them for itself. So is one named as a handler
(`@attr data-on-top boolean`, written `onTop`), and two that get the same name: `data-title` and
`title`, an attribute and a slot `title`, `data-size-2` and `data-size2`.

## Vite

A plugin that runs kachi and the React reader: it writes `design.css` and `design.ts` in `out`,
and again when a CSS file of the design system changes. An error stops a build; in development
it is shown over the page, and the files stay as they were.

```ts
import { kachi } from "kachi/readers/vite.mjs";

export default defineConfig({
  plugins: [kachi({ design: "design", out: "src" })],
});
```

[example/design](example/design) is a design system to try kachi on, and
[example/app](example/app) a small Vite and React application that uses it: `mise run wasm` here,
then `npm install` and `npm run dev` there.
