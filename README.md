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

Tokens are custom properties, each group saying which properties it is for:

```css
:root {
  /** @for padding gap */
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

## Checks

- Every token has a `@for` comment above it.
- Every tag in a component's comment is known and complete; a typo gets a "did you mean".

## JSON

```json
{
  "version": 1,
  "tokens": [{ "name": "--space-sm", "value": "8px", "properties": ["padding", "gap"], "line": 3 }],
  "components": [
    {
      "name": "Badge",
      "file": "components/Badge.css",
      "variants": [{ "name": "tone", "optional": false, "values": ["info", "danger"], "line": 3 }],
      "flags": [{ "name": "strong", "line": 4 }],
      "attrs": [],
      "children": { "kind": "nothing" },
      "parents": []
    }
  ]
}
```

Work in progress: the CSS rules are not read yet, so the comments are not checked against them.
