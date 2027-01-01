<p align="center"><img src="logo.svg" width="232" alt="kachi"></p>

# kachi

Write a design system in plain CSS. kachi checks it and generates typed React components from it. The
same CSS works in HTML and in any template.

It is for teams, and agents, that build many views with the same components. A view can only pass
what a component declares, and CSS that does not match what is declared is an error, with its fix.

## What you write

The tokens, with the properties each group is for:

```css
/* design/tokens.css */
:root {
  color-scheme: light dark;

  /** @for padding, gap */
  --space-sm: 8px;
  /** @for color */
  --color-info: light-dark(#1e40af, #dbeafe);
  --color-danger: light-dark(#991b1b, #fee2e2);
}
```

And one CSS file per component. The comment says what the component takes:

```css
/* design/components/badge.css */
/**
 * A short status label.
 * @attr data-tone info|danger
 * @content text
 */
span[data-component="badge"] {
  padding: var(--space-sm);
  &[data-tone="info"] { color: var(--color-info); }
  &[data-tone="danger"] { color: var(--color-danger); }
}
```

## What you get

A React component, with no `Badge.tsx` to write:

```tsx
import { Badge } from "./design";

<Badge tone="danger">Late</Badge>
<Badge tone="warning">Soon</Badge>                // type error: "warning" is not a tone
<Badge tone="info" className="mt-4">New</Badge>   // type error: no className
```

## Use it anywhere

The component above renders this HTML. The stylesheet needs nothing else, so you can write it by hand:

```html
<span data-component="badge" data-tone="danger">Late</span>
```

Or from any template, here Jinja:

```jinja
<span data-component="badge" data-tone="{{ tone }}">{{ label }}</span>
```

Only the React components are typed: in HTML or in a template, nothing reports `data-tone="dangr"`. To
generate components for another library, [`kachi json`](docs/json.md) gives what each one takes.

## What it catches

Three mistakes in `badge.css`:

```css
  &[data-tone="info"] { color: var(--space-sm); }          /* a size used as a color */
  &[data-tone="danger"] { color: var(--color-dnager); }    /* a typo */
  &[data-tone="success"] { color: var(--color-info); }     /* a tone the badge does not declare */
```

```
$ npx kachi check design

components/badge.css:9
  error  color: --space-sm is for padding, gap, not color  [token-not-for]
  fix    use a token for color: --color-info, --color-danger; or add color to the @for above --space-sm in tokens.css

components/badge.css:10
  error  var(--color-dnager): no such token  [unknown-token]
  fix    did you mean --color-danger? otherwise add --color-dnager to tokens.css

components/badge.css:11
  error  [data-tone="success"]: data-tone has no value success (info|danger)  [unknown-value]
  fix    add it: @attr data-tone info|danger|success

3 errors
```

It also reports a tone that is declared and never styled, and a component that styles another one.
[All the checks](docs/checks.md).

## What to know before you choose it

- A component takes only what its CSS file declares. There is no `className`, `style` or `ref`, and
  an `id` or an `aria-label` has to be declared like the rest.
- `color: red` and `padding: 13px` are accepted. kachi checks how tokens are used, not that you use one.
- Components have no behavior. They take `onClick` and the other handlers, but opening a dialog or
  changing tab is code of your application.
- Typed components exist for React only. kachi checks the CSS, not the pages written without them.
- kachi is at its first version, and what you write may still change.

[kachi, CSS Modules and StyleX](docs/compare.md) shows the same components written with each. Of four
mistakes like the ones above, CSS Modules reports none, or three with stylelint set up for it, and
StyleX reports two.

## Get started

With Vite and React:

```
npm install --save-dev kachi
```

Create the two files above, `design/tokens.css` and `design/components/badge.css`, then add the plugin:

```ts
// vite.config.ts
import react from "@vitejs/plugin-react";
import { kachi } from "kachi/readers/vite.mjs";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [kachi({ design: "design", out: "src" }), react()],
});
```

It writes `src/design.css` and `src/design.ts`, and again each time the design system changes:

```tsx
// src/App.tsx
import "./design.css";
import { Badge } from "./design";

export function App() {
  return <Badge tone="danger">Late</Badge>;
}
```

An error stops the build. In development, it is shown over the page.

The scripts of `package.json`:

```json
"scripts": {
  "dev": "vite",
  "check": "kachi check design",
  "build": "vite build && tsc -b"
}
```

`vite build` goes first: it writes `design.ts`, which `tsc` reads. The template of Vite has them the other
way, and its first build fails. `check` is only the CSS, for you or an agent while you write it: `tsc` after
it would read the `design.ts` of the last build. `build` checks both.

Each build writes `src/design.css` and `src/design.ts` again: put them in `.gitignore`.

Without Vite, the [command line](docs/react.md#generate-the-files) writes the same two files. In plain
HTML, the stylesheet is all you need:

```
npx kachi css design > design.css
```

### With an agent

```
Read node_modules/kachi/docs/writing.md. Write the components in design/components,
then run `npx kachi check design` and fix what it reports until it prints ok.
```

## Documentation

- [Writing a design system](docs/writing.md): tokens, components, components with several parts, and the
  stylesheet
- [Checks](docs/checks.md): every error of `kachi check`, with an example
- [React](docs/react.md): the props of the generated components, and how to generate them
- [JSON](docs/json.md): what kachi read, for another library or tool
- [Compare](docs/compare.md): kachi, CSS Modules and StyleX
- [example/design](example/design): a design system of 27 components, used by [example/app](example/app).
  To run it: `mise run wasm` here, then `npm install` and `npm run dev` there

## License

[MIT](LICENSE)
