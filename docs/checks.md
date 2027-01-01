# Checks

Every error of `kachi check`, by the code it prints between brackets. The error itself says where,
and how to fix it:

```
components/badge.css:9
  error  color: --space-sm is for padding, gap, not color  [token-not-for]
  fix    use a token for color: --color-info, --color-danger; or add color to the @for above --space-sm in tokens.css
```

The styles of a component are compared with its comment once its file has no other error, so fixing
one can show others.

## Tokens

### token-not-for

A token goes in the properties its `@for` lists.

```css
/* refused */
color: var(--space-sm);

/* ok */
color: var(--color-danger);
```

### unknown-token

A `var()` reads a token of `tokens.css`, a `@var` of the component, or a `@property` beside its rule.

```css
/* refused */
color: var(--color-dnager);

/* ok */
color: var(--color-danger);
```

### var-syntax

A `var()` holds one name, with no fallback value.

```css
/* refused */
padding: var(--space-sm, 4px);

/* ok */
padding: var(--space-sm);
```

### local-property

A component declares no custom property. A value shared by components is a token, and one that the view gives is a `@var`.

```css
/* refused */
--gap: 4px;

/* ok */
gap: var(--space-sm);
```

### token-without-for

Every token is under a `@for` comment.

```css
/* refused */
--space-sm: 8px;

/* ok */
/** @for padding, gap */
--space-sm: 8px;
```

## The comment of a component

### unknown-tag

The tags are `@attr`, `@var`, `@slot` and `@content`.

```css
/* refused */
@atr href string

/* ok */
@attr href string
```

### tag-syntax

A tag is written in one way. Its text goes after a hyphen.

```css
/* refused */
@attr data-tone info | danger
@attr href string The address.
@attr open? boolean
@attr data-size number
@var --width length

/* ok */
@attr data-tone info|danger
@attr href string - The address.
@attr open boolean
@attr data-size sm|lg
@var --width number
```

### unstyled

Each value of a `data-*` attribute has a style, and a `@var` is read. An attribute of the browser, such as `href`, needs no style.

```css
/* refused */
@attr data-tone info|danger

&[data-tone="info"] { … }

/* ok */
@attr data-tone info|danger

&[data-tone="info"] { … }
&[data-tone="danger"] { … }
```

### fixed-attr

An attribute is fixed in the selector or declared with `@attr`, not both.

```css
/* refused */
@attr type string

input[type="checkbox"][data-component="checkbox"] { … }

/* ok */
input[type="checkbox"][data-component="checkbox"] { … }
```

## Its styles

### undeclared-style

An attribute that is styled is declared. Otherwise a view has no way to set it.

```css
/* refused */
&[data-tone="info"] { … }          /* with no @attr data-tone */
&[aria-selected="true"] { … }      /* with no @attr aria-selected */

/* ok */
@attr aria-selected true|false

&[aria-selected="true"] { … }
```

### unknown-value

The value that is styled is one the `@attr` lists.

```css
/* refused */
@attr data-tone info|danger

&[data-tone="success"] { … }

/* ok */
@attr data-tone info|danger|success

&[data-tone="success"] { … }
```

### wrong-style

A style fits the type of its attribute.

```css
/* refused */
&[data-tone] { … }                 /* data-tone is a set of values */
&:not([data-tone]) { … }           /* data-tone is required */
&[open="true"] { … }               /* open is a boolean: there or not */

/* ok */
&[data-tone="info"] { … }
&:not([data-tone]) { … }           /* with @attr data-tone? info|danger */
&[open] { … }
```

### selector-syntax

A component styles its own element and its parts, and nothing else on the page.

```css
/* refused */
& section { … }
&.active { … }
& > h2 { … }
&:not(:hover) { … }
.card { … }                        /* for the rule of the component */

/* ok */
&:hover, &:focus-visible { … }
&::before { … }
@media (width < 600px) { … }
& > h2[data-slot="header"] { … }
&[data-tone="danger"] > h2[data-slot="header"] { … }
section[data-component="card"] { … }
```

## Parts

### part-without-slot

The comment above a part says how many its slot takes.

```css
/* refused */
& > h2[data-slot="header"] { … }

/* ok */
/** @slot optional */
& > h2[data-slot="header"] { … }
```

### slot-host

`@slot` is for a part. The component of a file fills no slot.

```css
/* refused */
/** @slot one */
section[data-component="card"] { … }

/* ok */
section[data-component="card"] { … }
```

### slots-and-content

A component has parts or `@content`, not both. Free content among parts is a part too.

```css
/* refused */
@content

& > h2[data-slot="header"] { … }

/* ok */
/** @slot optional */
& > h2[data-slot="header"] { … }
/**
 * @slot one
 * @content
 */
& > div[data-slot="body"] { … }
```

## Names and files

### invalid-name

A name is in lowercase, in words joined by hyphens, as HTML writes it. A `@var` starts with two hyphens. An attribute or an element of the browser keeps its capitals: `viewBox`.

```css
/* refused */
@attr data-fullWidth boolean
@var progress number
section[data-component="DatePicker"] { … }

/* ok */
@attr data-full-width boolean
@var --progress number
section[data-component="date-picker"] { … }
```

### wrong-name

A component has the name of its file.

```css
/* refused */
/* components/card.css */
section[data-component="panel"] { … }

/* ok */
/* components/card.css */
section[data-component="card"] { … }
```

### duplicate

An attribute, a var, a slot or a token is declared once. A `@var` does not have the name of a token.

The name of a `@keyframes` or a `@property` is declared once in the whole design system, and is not the name of a token: it is
global to the page, and a browser only keeps the last one.

```css
/* refused */
@attr href string
@attr href? string

/* ok */
@attr href string
```

```css
/* refused */
@keyframes pulse { … }             /* in components/dot.css */
@keyframes pulse { … }             /* in components/wheel.css */

/* ok */
@keyframes dot-pulse { … }
@keyframes wheel-pulse { … }
```

### css-syntax

The CSS is well formed. kachi reports one such error per file, and nothing else in that file until it is fixed.

```css
/* refused */
color red;
padding: calc(1px + 2px;

/* ok */
color: red;
padding: calc(1px + 2px);
```

### file-syntax

Each file holds one kind of thing.

| File | Holds |
|---|---|
| `tokens.css` | `:root`, with the tokens and `color-scheme` |
| `base.css` | rules for `html` and `body`, with declarations only |
| `components/card.css` | the rule of `card`, with `@keyframes`, `@property` and `@font-face` beside it if needed |

The parts of a component are declared in its rule itself, not in a `@media` or a `&:hover { … }`.

The rule of a component holds no at-rule but `@media`, `@container`, `@supports` and `@starting-style`:

```css
/* refused */
@scope (.card) { … }
@keyframes pulse { … }             /* it goes beside the rule */

/* ok */
@media (width < 600px) { … }
```
