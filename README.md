<p align="center"><img src="logo.svg" width="232" alt="kachi"></p>

# kachi

A design system written in plain CSS, checked by a CLI, used from React with types.

You write a component as one CSS file. A comment declares what it accepts, the CSS styles it:

```css
/**
 * A short status label.
 * @attr data-tone info|danger
 * @attr data-strong boolean
 * @content text
 */
span[data-component="badge"] {
  padding: var(--space-sm);
  &[data-tone="info"] { color: var(--color-info); }
  &[data-strong] { font-weight: bold; }
}
```

kachi says what does not match, and how to fix it:

```
$ npx kachi check design

components/badge.css:3
  error  @attr data-tone: no style for danger  [unstyled]
  fix    add &[data-tone="danger"] { … } in the rule of badge, or remove the value

1 error
```

Once it passes, a view gets a typed component, and cannot write a badge the design system does
not have:

```tsx
import { Badge } from "./design";

<Badge tone="danger" strong>Late</Badge>
```

No class names and nothing of kachi in the page: it loads one stylesheet, and the HTML is
`<span data-component="badge" data-tone="danger" data-strong>Late</span>`, with or without React.

The design system is strict. A generated component takes the props its CSS file declares and
nothing else: it has no `className` and no `style`, so a view cannot add a style of its own.

The components do not depend on a library. A component is a CSS file, and React is one way to
use it: kachi also writes what it read as JSON, which a reader for another library can use, and
plain HTML needs no reader at all. Only the React reader exists today.

## Install

```
npm install kachi
```

```
npx kachi check [dir]   # report what does not match
npx kachi css [dir]     # write the stylesheet a page loads
npx kachi json [dir]    # write what kachi understood, for other tools
```

`dir` is the design system: `tokens.css`, `components/*.css`, and `base.css` if it styles the page.
Without it, the current directory. Node 18 or later, any platform.

## With Vite and React

A plugin writes `design.css` and `design.ts` in `out`, and again when a CSS file of the design
system changes. An error stops a build; in development it is shown over the page.

```ts
import { kachi } from "kachi/readers/vite.mjs";

export default defineConfig({
  plugins: [kachi({ design: "design", out: "src" })],
});
```

```tsx
import "./design.css";
import { Badge, Card } from "./design";
```

## With an agent

This page holds everything there is to write. Give it to your agent:

```
Read node_modules/kachi/README.md. Write the components in design/components,
then run `npx kachi check design` and fix what it reports until it prints ok.
```

## Writing a design system

### Tokens

`tokens.css` holds `:root`, with `color-scheme` and the tokens. Each group says which properties
it is for:

```css
:root {
  color-scheme: light dark;

  /** @for padding, gap */
  --space-sm: 8px;
  /** @for color, border-color */
  --color-info: light-dark(#1e40af, #dbeafe);
  --color-danger: light-dark(#991b1b, #fee2e2);
}
```

A component reads a token with `var(--space-sm)`, in a property its `@for` lists: `--space-sm`
goes in `padding`, not in `color`. No fallback value, and no custom property declared in a
component. The theme is the system's; a page forces one with `color-scheme` on its root.

### A component

`components/badge.css` holds one rule, `element[data-component="badge"]`, named as its file, in
lowercase with hyphens (`date-picker`). The comment above it describes the component, then
declares what it takes, one tag per line:

- `@attr data-tone info|danger`: an attribute of the component's own, there for the style. A
  `data-*` is a set of values or `boolean`, and each value is styled.
- `@attr href string`, `@attr open boolean`, `@attr aria-selected true|false`: an attribute of the
  browser, named as HTML writes it. The type is `string`, `number`, `boolean` or a set of values.
- `@attr href? string`: a `?` makes it optional. `boolean` is present or absent and takes no `?`.
- `@var --progress number`: a free value given to each instance, read in the CSS with
  `var(--progress)`. `number` is the only type for now.
- `@content` (any content) or `@content text`.

Text about a tag goes after a hyphen, and the lines under it go on with its text:

```css
/**
 * @attr data-tone info|danger - The kind of status.
 *   - info: a neutral fact
 *   - danger: a problem
 */
```

An attribute written before `data-component` is fixed, the same on every instance:
`input[type="checkbox"][data-component="checkbox"]`.

### Its styles

A rule nested in the component is about the same element. No class, no descendant:

```css
button[data-component="button"] {
  &[data-tone="danger"] { … }       /* a value of an @attr */
  &[data-strong] { … }              /* a boolean @attr */
  &:not([data-tone]) { … }          /* an optional @attr left out */
  &:hover, &:focus-visible { … }
  &::before { … }
}
```

`@keyframes`, `@property` and `@font-face` go beside the rule; nothing else does.

### Parts

A part is a component nested in the rule of its host, for what only makes sense inside it. Its
selector names the slot it fills, and its comment says how many the slot takes: `@slot one`,
`@slot optional` or `@slot multiple`.

```css
/**
 * A box that groups a header and one or more bodies.
 * @attr data-tone? info|danger
 */
section[data-component="card"] {
  border: 1px solid var(--color-border);
  &[data-tone="info"] { border-color: var(--color-info); }
  &[data-tone="danger"] { border-color: var(--color-danger); }

  /**
   * @slot optional
   * @content text
   */
  & > h2[data-slot="header"] { font-size: var(--font-size-md); }

  /**
   * @slot multiple
   * @content
   */
  & > div[data-slot="bodies"] { padding: var(--space-md); }

  /* a part in a state of its host */
  &[data-tone="danger"] > h2[data-slot="header"] { color: var(--color-danger); }
}
```

A part takes `@attr`, `@var` and parts of its own, like any component. A component takes parts or
`@content`, not both.

### The page

`base.css` is optional: rules for `html` and `body`, with declarations only. Anything else is a
component.

## Using it from React

`design.ts` exports one function per component, named as React names one: `date-picker` is
`DatePicker`.

```tsx
<Card
  tone="danger"
  header={{ children: "Invoice 42" }}
  bodies={[{ children: "Unpaid." }, { key: "note", children: <Badge tone="info">Sent</Badge> }]}
  onClick={open}
/>
```

```html
<section data-component="card" data-tone="danger">
  <h2 data-slot="header">Invoice 42</h2>
  <div data-slot="bodies">Unpaid.</div>
  <div data-slot="bodies"><span data-component="badge" data-tone="info">Sent</span></div>
</section>
```

- A `data-*` attribute is a prop without `data-`, in camelCase: `data-full-width` is `fullWidth`.
  An attribute of the browser keeps its name: `href`, `"aria-label"`.
- A `@var --max-width` is the prop `maxWidth`.
- `@content` is `children`; `@content text` takes a string.
- A slot is a prop that takes the props of its part: an object, or an array for `@slot multiple`,
  where an item can have a `key`.
- Every component and every part takes the handlers of its element (`onClick`, `onChange`), with
  nothing to declare.

## More

- [docs/checks.md](docs/checks.md): everything `kachi check` verifies.
- [docs/react.md](docs/react.md): the file the React reader writes, and what it refuses.
- [docs/css.md](docs/css.md): the stylesheet and its layers.
- [docs/json.md](docs/json.md): the JSON, to write another reader.
- [example/design](example/design) is a design system to try kachi on, and
  [example/app](example/app) a small Vite and React application that uses it: `mise run wasm` here,
  then `npm install` and `npm run dev` there.
