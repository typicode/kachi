# JSON

`kachi json [dir]` writes what kachi understood, for other tools to generate code from. Nothing is
written when there is an error.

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
