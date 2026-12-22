# kachi, CSS Modules and StyleX

The same badge written with each, then the mistakes that each one reports.

## A badge

kachi: one file. The React component is generated.

```css
/* design/components/badge.css */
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

CSS Modules: two files.

```css
/* Badge.module.css */
.badge {
  padding: var(--space-sm);

  &.info { color: var(--color-info); }
  &.danger { color: var(--color-danger); }
  &.strong { font-weight: bold; }
}
```

```tsx
// Badge.tsx
import clsx from "clsx";
import styles from "./Badge.module.css";

type Props = { tone: "info" | "danger"; strong?: boolean; children: string };

export function Badge({ tone, strong, children }: Props) {
  return <span className={clsx(styles.badge, styles[tone], strong && styles.strong)}>{children}</span>;
}
```

StyleX: one file, with the styles in TypeScript.

```tsx
// Badge.tsx
import * as stylex from "@stylexjs/stylex";
import { colors, space } from "./tokens.stylex";

const styles = stylex.create({
  base: { padding: space.sm },
  info: { color: colors.info },
  danger: { color: colors.danger },
  strong: { fontWeight: "bold" },
});

type Props = { tone: "info" | "danger"; strong?: boolean; children: string };

export function Badge({ tone, strong, children }: Props) {
  return <span {...stylex.props(styles.base, styles[tone], strong && styles.strong)}>{children}</span>;
}
```

A view uses the three in the same way:

```tsx
<Badge tone="danger" strong>Late</Badge>
```

## Four mistakes

| | kachi | CSS Modules | StyleX |
|---|---|---|---|
| A size used as a color | error | passes | passes |
| A token that does not exist | error | passes | error of `tsc` |
| A tone that the badge does not have | error | passes | passes |
| A component that styles another | error | passes | error of the build |

With kachi:

```css
/* components/badge.css */
/**
 * A short status label.
 * @attr data-tone info|danger
 * @content text
 */
span[data-component="badge"] {
  padding: var(--space-sm);
  &[data-tone="info"] { color: var(--space-sm); }
  &[data-tone="danger"] { color: var(--color-dnager); }
  &[data-tone="success"] { color: var(--color-info); }
}

/* components/profile.css */
/**
 * A person.
 * @content
 */
div[data-component="profile"] {
  padding: var(--space-md);
  & section { padding: 0; }
}
```

```
$ npx kachi check design

components/badge.css:8
  error  color: --space-sm is for padding, gap, not color  [token-not-for]
  fix    use a token for color: --color-info, --color-danger; or add color to the @for above --space-sm in tokens.css

components/badge.css:9
  error  var(--color-dnager): no such token  [unknown-token]
  fix    did you mean --color-danger? otherwise add --color-dnager to tokens.css

components/badge.css:10
  error  [data-tone="success"]: data-tone has no value success (info|danger)  [unknown-value]
  fix    add it: @attr data-tone info|danger|success

components/profile.css:7
  error  & section: it styles another element than the component's  [selector-syntax]
  fix    make it a part: & > h2[data-slot="header"] { … }, with @slot in its comment; a component of its own is styled in its own file

4 errors
```

With CSS Modules, this builds, and `tsc` and stylelint-config-standard report nothing:

```css
/* Badge.module.css */
.badge {
  padding: var(--space-sm);

  &.info { color: var(--space-sm); }
  &.danger { color: var(--color-dnager); }
  &.success { color: var(--color-info); }
}

/* Profile.module.css */
.profile {
  padding: var(--space-md);

  & section { padding: 0; }
}
```

stylelint reports three of the four with a plugin and two more rules. Only the tone still passes:

```json
{
  "extends": "stylelint-config-standard",
  "plugins": ["stylelint-value-no-unknown-custom-properties"],
  "rules": {
    "csstools/value-no-unknown-custom-properties": [true, { "importFrom": ["src/tokens.css"] }],
    "declaration-property-value-allowed-list": { "/color$/": ["/^var\\(--color-[a-z-]+\\)$/"] },
    "selector-max-type": 0
  }
}
```

With StyleX:

```tsx
// Badge.tsx
const styles = stylex.create({
  base: { padding: space.sm },
  info: { color: space.sm },           // passes
  danger: { color: colors.dnager },    // tsc: Property 'dnager' does not exist. Did you mean 'danger'?
  success: { color: colors.info },     // passes
});

// Profile.tsx
const styles = stylex.create({
  profile: {
    padding: space.md,
    "& section": { padding: 0 },       // the build: Invalid pseudo or at-rule
  },
});
```

## A tone with no style

`warning` is added to the tones, and its style is forgotten. kachi reports it (`unstyled`). `tsc`
reports it with StyleX, and with CSS Modules when typed-css-modules writes their types. With CSS Modules
alone, nothing does, and the badge has no color.

## What else differs

| | kachi | CSS Modules | StyleX |
|---|---|---|---|
| Styles are written in | CSS | CSS | TypeScript |
| The React component | generated | by hand | by hand |
| Logic in the component | no | yes | yes |
| `className` or `style` from a view | never | if the component passes it on | if the component passes it on |
| In HTML written by hand | yes | no, class names are hashed | no, class names are generated |

Other tools check other things. Panda CSS with `strictTokens` refuses a size used as a color, and refuses
`color: "red"` too, which kachi accepts. vanilla-extract reports a token that does not exist, and accepts
a size used as a color.

## What was run

On 22 December 2026: production builds with Vite 8.4, React 19.3 and TypeScript 7.0; StyleX 0.19 with every
rule of its ESLint plugin; stylelint 18.2 with stylelint-config-standard 41 and
stylelint-value-no-unknown-custom-properties 7; typed-css-modules 0.9; Panda CSS 2.7; vanilla-extract 1.21.
