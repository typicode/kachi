# kachi

A design system written in plain CSS, checked by a CLI.

Each component is one CSS file. A comment declares what it accepts, the CSS styles it:

```css
/**
 * A short status label.
 * @variant tone info|danger
 * @flag strong
 */
span[data-component="Badge"] {
  padding: var(--space-sm);
  &[data-tone="danger"] { color: var(--color-danger); }
}
```

A slot is a named place for another component, which names its hosts in return:

```css
/**
 * @slot header? CardHeader
 * @slot bodies CardBody+
 */
section[data-component="Card"] { … }
```

```css
/**
 * @host Card
 * @children
 */
div[data-component="CardBody"] { … }
```

Tokens are custom properties, each group saying which properties it is for:

```css
:root {
  /** @for padding, gap */
  --space-sm: 8px;
}
```

kachi reads both, reports what does not match, and writes what it understood as JSON, for other
tools to generate code from.

## Usage

```
kachi check [dir]
kachi json [dir]
```

`dir` holds `tokens.css` and `components/*.css`. Without it, the current directory.

## Tags

A `?` after a name makes it optional.

- `@variant tone info|danger`, `@variant size? sm|lg`.
- `@flag strong`: present or absent.
- `@attr value string`, `@attr placeholder? string`.
- `@slot header CardHeader`, `@slot header? CardHeader` (can be left empty), `@slot bodies CardBody+`
  (takes several). Rendered in the order of the lines.
- `@children` (any content) or `@children text`. Not with `@slot`.
- `@host Card`, `@host Card|Dialog`: only rendered by these components.

## Checks

- Every token has a `@for` comment above it.
- Every tag is known and complete; a typo gets a "did you mean".
- A component takes slots or free content, not both.
- A slot and a `@host` agree: the component in a slot names that host, and a host has a slot
  for each component that names it.

## JSON

```json
{
  "version": 1,
  "tokens": [{ "name": "--space-sm", "value": "8px", "properties": ["padding", "gap"], "line": 3 }],
  "components": [
    {
      "name": "Card",
      "file": "components/Card.css",
      "variants": [{ "name": "tone", "optional": false, "values": ["info", "danger"], "line": 3 }],
      "flags": [{ "name": "strong", "line": 4 }],
      "attrs": [{ "name": "id", "optional": true, "type": "string", "line": 5 }],
      "slots": [{ "name": "header", "optional": true, "component": "CardHeader", "multiple": false, "line": 6 }],
      "children": "none",
      "hosts": []
    }
  ]
}
```

`children` is `none`, `any` or `text`.

Work in progress: the CSS rules are not read yet, so the comments are not checked against them.
[example/design](example/design) is a design system to try kachi on.
