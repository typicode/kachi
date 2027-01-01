# React

kachi generates one file, `design.ts`, with a typed component for each CSS file. It depends on React
only: nothing of kachi runs in the page.

```tsx
import { Badge, Card } from "./design";

<Card
  tone="danger"
  header={{ children: "Invoice 42" }}
  bodies={[{ children: "Unpaid." }, { children: <Badge tone="info">Sent</Badge> }]}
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

## From the CSS to the props

| In the CSS | In React |
|---|---|
| `components/date-picker.css` | `<DatePicker />` |
| `@attr data-tone info\|danger` | `tone="info"` |
| `@attr data-tone? info\|danger` | `tone` can be left out |
| `@attr data-full-width boolean` | `fullWidth` |
| `@attr href string` | `href="/"`: an attribute of the browser keeps its HTML name |
| `@attr aria-invalid? true\|false` | `aria-invalid={invalid}`, a boolean |
| `@var --max-width number` | `maxWidth={40}`, written `style="--max-width: 40"` |
| `@content` | `children`, any node |
| `@content text` | `children`, a string, a number or both: `{count} late` |
| a part with `@slot one` | `header={{ children: "Invoice 42" }}`, the props of the part |
| a part with `@slot optional` | the same, and it can be left out |
| a part with `@slot multiple` | `bodies={[{ children: "Paid." }]}`, an array, that can be empty |

## With nothing to declare

- Every component and every part takes the handlers of its element, typed by React: `onClick`, `onChange`.
- A `select` and a `textarea` take `value` and `defaultValue`.
- An item of a `@slot multiple` takes a `key`, for a list that changes. Without one, its position is
  the key:

```tsx
<List items={tickets.map((ticket) => ({ key: ticket.id, children: ticket.title }))} />
```

## What a component does not take

- `className`, `style` and `ref`.
- An attribute that its CSS file does not declare, `id` included. `<Badge aria-label="Late">` is a type error:
  declare it, `@attr aria-label? string`.

TypeScript does not report an undeclared `data-*`, nor an `aria-*` that does not exist: `<Badge data-testid="late">`
compiles, and the attribute is not in the HTML.

## Generate the files

With Vite, the plugin writes `design.css` and `design.ts` in `out`, at the start and each time the
design system changes:

```ts
// vite.config.ts
import react from "@vitejs/plugin-react";
import { kachi } from "kachi/readers/vite.mjs";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [kachi({ design: "design", out: "src" }), react()],
});
```

With another tool, from the command line:

```
npx kachi css design > src/design.css
npx kachi json design | node node_modules/kachi/readers/react.mjs > src/design.ts
```

As scripts of `package.json`, before `tsc` and the build, which read these files:

```json
"scripts": {
  "check": "kachi check design",
  "design": "kachi css design > src/design.css && kachi json design | node node_modules/kachi/readers/react.mjs > src/design.ts",
  "build": "npm run design && tsc --noEmit && your-build"
}
```

## Errors

Some design systems pass `kachi check` and cannot be written in React. The generator refuses:

- a prop named `key` or `ref`, or named as a handler: `data-on-top` would be `onTop`
- two props with the same name: `data-title` and `title`
- two components with the same name: `col-2` and `col2`
- `@attr value` on a `select` or a `textarea`, which take it already

And `tsc` reports, in `design.ts`, an attribute that React does not take on this element, or not with
this type: `@attr href string` on a `div`, `@attr href number` on an `a`.
