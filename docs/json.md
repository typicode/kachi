# JSON

What kachi read in the design system, for a tool that generates code from it. The React components are
generated from this JSON and nothing else.

```
npx kachi json design
```

Nothing is written when there is an error.

```css
/* components/card.css */
/**
 * A box that groups a header and some content.
 * @attr data-tone? info|danger - The severity.
 * @attr data-strong boolean
 */
section[data-component="card"] {
  padding: var(--space-sm);
  &[data-tone="info"], &[data-tone="danger"], &[data-strong] { … }
  /**
   * @slot optional
   * @content text
   */
  & > h2[data-slot="header"] { … }
}
```

```json
{
  "version": 1,
  "tokens": [
    { "name": "--space-sm", "value": "8px", "properties": ["padding", "gap"], "line": 3 }
  ],
  "components": [
    {
      "name": "card",
      "file": "components/card.css",
      "element": "section",
      "fixed": [],
      "description": "A box that groups a header and some content.",
      "attrs": [
        { "name": "data-tone", "optional": true, "type": "info|danger", "doc": "The severity.", "line": 3 },
        { "name": "data-strong", "optional": true, "type": "boolean", "doc": "", "line": 4 }
      ],
      "vars": [],
      "slots": [
        {
          "name": "header",
          "arity": "optional",
          "line": 13,
          "component": {
            "file": "components/card.css",
            "element": "h2",
            "fixed": [],
            "description": "",
            "attrs": [],
            "vars": [],
            "slots": [],
            "content": "text",
            "contentDoc": ""
          }
        }
      ],
      "content": "none",
      "contentDoc": ""
    }
  ]
}
```

| Field | What it holds |
|---|---|
| `version` | the version of this format: check it, and refuse one you do not know |
| `fixed` | the attributes written in the selector, `{ "name": "type", "value": "checkbox" }`; `value` is `null` for one with no value |
| `attrs` | each `@attr`; `type` is `string`, `number`, `boolean` or the values, `info\|danger` |
| `vars` | each `@var`, with the fields of an attribute: `{ "name": "--progress", "type": "number", … }` |
| `slots` | each part, in the order of the CSS; `component` has the fields of any component, without `name` |
| `arity` | `one`, `optional` or `multiple`, as `@slot` says |
| `content` | `any` for `@content`, `text` for `@content text`, `none` without it |
| `description`, `doc`, `contentDoc` | the text of the comment, empty when there is none |
| `line` | the line in the file, to report an error |

The styles are not in the JSON. The generator of the React components is
[one file of 300 lines](../npm/kachi/readers/react.mjs), and shows how to write another.
