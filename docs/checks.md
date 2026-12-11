# Checks

What `kachi check` verifies. Each error names the file and the line, and says how to fix it.

- The CSS is well formed: nothing left open, nothing that is neither a declaration nor a rule. One such error per file;
  when `tokens.css` cannot be read, it is the only error: nothing can be checked without the tokens.
- A component's CSS is one rule, written `element[data-component="name"]`, with the name of its
  file. An attribute before `data-component` is fixed: `input[type="checkbox"][data-component="checkbox"]`,
  or with no value, `select[multiple][data-component="multi-select"]`.
  Only `@keyframes`, `@property` and `@font-face` go beside the rule.
- A rule nested in it is about the same element: `&[data-tone="info"]`, `&[data-strong]`,
  `&:not([data-tone])`, `&:hover`, `&::before`, several separated by commas. No class.
- Or it is a part, written `& > element[data-slot="name"]`: a component like the others, checked as
  one, with its doc comment right above it and parts of its own. It is declared in the rule itself,
  not in `&:hover { … }` or a `@media`. The name of a slot is its host's own: `header` can be a slot
  of `card` and of `dialog`.
- A part in a state of its host is written after it, the state before the `>`:
  `&[data-tone="danger"] > h2[data-slot="header"]`. The state is checked as the host's, what
  the rule holds as the part's. Nothing else reaches another element.
- The comment and the CSS agree: every attribute styled is an `@attr`, styled as its type allows.
  `&[data-tone="info"]` needs `@attr data-tone info|…`, `&[open]` needs `@attr open boolean`, and
  `&:not([data-tone])` needs `data-tone` to be optional. A `string` or a `number` has no value to style.
- A `data-*` attribute is styled: each of its values, or itself when it is `boolean`. An attribute of
  the browser (`href`) does not have to be.
- An attribute fixed in the selector is written once, is not also an `@attr`, is not styled in the
  rule (it is the same on every instance), and is no `data-*`: those are chosen by the view.
- A `@var --progress` is read by a `var(--progress)`, and its name is not a token's. `style` is kept
  for the vars: it is no `@attr`, and no fixed attribute.
- `tokens.css` holds `:root` with the tokens and `color-scheme`. Nothing else.
- Every token has a `@for` comment above it, and is declared once.
- `base.css` holds rules for `html` and `body`, with declarations only: the page. Anything else
  is a component.
- A `var(--x)` in a component or in `base.css` reads a token, in a property its `@for` lists: `--space-sm` goes in
  `padding`, not in `color`. No fallback value, and no custom property declared in a component
  (a `@property` beside the rule is one of its own).
- The values of a set are each written once, none empty, and there are two or more: with one value,
  an attribute is there or not, `boolean`.
- Every tag is known and complete, with nothing after it but ` - ` and its text; a typo gets a
  "did you mean".
- A name is written as HTML writes it, in lowercase with hyphens: `data-tone`, `aria-label`,
  `header-row` for a slot, and `--max-width` for a var, with the two hyphens of a custom property. An element and an attribute of the browser keep
  their capitals (`foreignObject`, `viewBox`). A component is named the same way: `date-picker`, in `components/date-picker.css`.
- An attribute, a var and a slot are each declared once. No `@attr` is `data-slot` or
  `data-component`: kachi reads them.
- A part has no name of its own, only the slot it fills: `header` of `card`.
- A component takes parts or free content, not both, and writes `@content` once at most.
- A part is written once, and says how many its slot takes. `@slot` is for a part only: the
  component of a file fills no slot.
