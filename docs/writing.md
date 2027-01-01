# Writing a design system

Everything there is to write, in three kinds of files:

```
design/
  tokens.css          the tokens
  base.css            optional: html and body
  components/
    badge.css         one component per file
    card.css
```

```
npx kachi check design
```

It prints `ok`, or what does not match and how to fix it.

## Tokens

`tokens.css` holds `:root`, with `color-scheme` and the tokens. A comment says which properties the
tokens under it are for:

```css
:root {
  color-scheme: light dark;

  /** @for padding, gap */
  --space-sm: 8px;
  --space-md: 12px;
  /** @for color, border, border-color */
  --color-fg: light-dark(#101828, #f2f4f7);
  --color-border: light-dark(#d0d5dd, #343a40);
  --color-info: light-dark(#1e40af, #dbeafe);
  --color-danger: light-dark(#991b1b, #fee2e2);
  /** @for font-size */
  --font-size-md: 15px;
}
```

```css
padding: var(--space-sm);         /* ok */
padding: var(--color-info);       /* refused: --color-info is not for padding */
padding: var(--space-sm, 4px);    /* refused: no fallback value */
--gap: 4px;                       /* refused in a component: tokens are in tokens.css */
```

The theme is the system's. A page forces one with `color-scheme` on its root.

## A component

`components/badge.css` holds one rule, `element[data-component="badge"]`. The name is the file's,
in lowercase with hyphens (`date-picker`). The comment above the rule describes the component and
declares what it takes, one tag per line:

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
  &[data-tone="danger"] { color: var(--color-danger); }
  &[data-strong] { font-weight: bold; }
}
```

```html
<span data-component="badge" data-tone="danger" data-strong>Late</span>
```

The tags:

```css
/**
 * @attr data-tone info|danger - Its own attribute: a set of values, each one styled.
 * @attr data-strong boolean - Its own attribute: present or absent.
 * @attr href string - An attribute of the browser, named as HTML writes it.
 * @attr tabindex number
 * @attr open boolean
 * @attr aria-selected true|false
 * @attr target? _self|_blank - A ? makes it optional. A boolean takes no ?.
 * @var --progress number - A free value for each instance, read with var(--progress).
 * @content text - Text only. @content alone takes any content.
 */
```

A `@var` is given in the `style` of the element:

```css
/**
 * How far a task is.
 * @var --progress number
 */
div[data-component="progress-bar"] {
  width: calc(var(--progress) * 1%);
}
```

```html
<div data-component="progress-bar" style="--progress: 40"></div>
```

Text about a tag goes after a hyphen, as above, and the lines under it go on with its text:

```css
/**
 * @attr data-tone info|danger - The kind of status.
 *   - info: a neutral fact
 *   - danger: a problem
 */
```

An attribute written before `data-component` is fixed, the same on every instance:

```css
input[type="checkbox"][data-component="checkbox"] { … }
```

## Its styles

A rule nested in the component is about the same element. No class, no descendant:

```css
button[data-component="button"] {
  &[data-tone="danger"] { … }       /* a value of an @attr */
  &[data-strong] { … }              /* a boolean @attr */
  &:not([data-tone]) { … }          /* an optional @attr left out */
  &:hover, &:focus-visible { … }
  &::before { … }
  @media (width < 600px) { … }
}
```

In the rule go `@media`, `@container`, `@supports` and `@starting-style`. Beside it go `@keyframes`,
`@property` and `@font-face`: a browser does not read them inside a rule. No other at-rule is accepted.

The name of a `@keyframes` or a `@property` is global to the page, so it is declared once in the design system:

```css
/* components/dot.css */
div[data-component="dot"] { animation: dot-pulse 1s; }
@keyframes dot-pulse { to { opacity: 0; } }
```

## Parts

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

```html
<section data-component="card" data-tone="danger">
  <h2 data-slot="header">Invoice 42</h2>
  <div data-slot="bodies">Unpaid.</div>
  <div data-slot="bodies"><span data-component="badge" data-tone="info">Sent</span></div>
</section>
```

A part takes `@attr`, `@var` and parts of its own, like any component. A component takes parts or
`@content`, not both.

## The page

`base.css` is optional: rules for `html` and `body`, with declarations only. Anything else is a
component.

```css
body {
  margin: 0;
  color: var(--color-fg);
}
```

## The stylesheet

```
npx kachi css design > design.css
```

It is the file a page loads: your CSS as you wrote it, in three layers. Nothing is written when there
is an error.

```css
@layer kachi.tokens, kachi.base, kachi.components;

@layer kachi.tokens { … }        /* tokens.css */
@layer kachi.base { … }          /* base.css */
@layer kachi.components { … }    /* components/*.css */
```

A component wins over `base.css`, whatever the selectors. CSS of the page that is in no layer wins over
all three.

## Next

- [checks.md](checks.md): every error of `kachi check`.
- [react.md](react.md): the generated React components.
