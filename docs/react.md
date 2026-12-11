# React

A reader of the JSON, in JavaScript, with no dependency. It writes one TypeScript file, the
props of each component and the function that renders it:

```
kachi json design | node node_modules/kachi/readers/react.mjs > design.ts
```

```ts
import { createElement } from "react";
import type { ComponentProps, JSX, Key, ReactElement, ReactNode } from "react";

export type Handlers<E extends keyof JSX.IntrinsicElements> = Pick<ComponentProps<E>, Extract<keyof ComponentProps<E>, `on${string}`>>;
export type Keyed<T> = T & { key?: Key };

/** A framed block of content. */
export type CardProps = Handlers<"section"> & {
  /** The severity. */
  tone: "info" | "danger";
  strong?: boolean;
  id?: string;
  header?: Handlers<"h2"> & { children: string };
  bodies: readonly Keyed<Handlers<"div"> & { children: ReactNode }>[];
};

export function Card(props: CardProps): ReactElement {
  return createElement(
    "section",
    { ...handlers(props), "data-component": "card", "data-tone": props.tone, "data-strong": props.strong ? "" : undefined, id: props.id satisfies ComponentProps<"section">["id"] },
    props.header && createElement("h2", { ...handlers(props.header), "data-slot": "header" }, props.header.children),
    props.bodies.map((item, index) => createElement("div", { ...handlers(item), "data-slot": "bodies", key: item.key ?? index }, item.children)),
  );
}
```

A slot takes the props of its part, and the host writes the part itself: a part has no type and no
function of its own. A slot that takes several is an array, which a `.map` can fill. A view imports the others and cannot write a component another way than the design system allows:

```tsx
import { Card } from "./design";

<Card tone="info" header={{ children: "Invoice 42" }} bodies={[{ children: "Paid." }]} />
```

```html
<section data-component="card" data-tone="info">
  <h2 data-slot="header">Invoice 42</h2>
  <div data-slot="bodies">Paid.</div>
</section>
```

An item of a slot that takes several can have a `key`, for a list that changes:
`rows: tickets.map((ticket) => ({ key: ticket.id, cells: […] }))`. Without it, its place is the key.

A component is named as React names one: `date-picker` is `DatePicker`. Two that get the same name
(`col-2` and `col2`) are refused.
A component and each of its parts take the handlers of their element (`onClick`, `onChange`), typed
as React types them: nothing to declare. A
`@var --progress number` is a `progress` prop, written as `style={{ "--progress": 40 }}`.
A `data-*` attribute is a prop without `data-`, in camelCase: `@attr data-full-width boolean` is
`fullWidth`. An attribute of the browser keeps its name (`"aria-label"`) and is written with
`satisfies`: tsc refuses `design.ts` when React does not take its type for
this attribute of the element (`@attr href number`, or `@attr href string` on a `div`).
A fixed attribute with no value is written `multiple: true`, with `satisfies` too: tsc refuses one that is not boolean (`img[alt]`).
A set of `true` and `false` is a `boolean` prop: `@attr aria-invalid? true|false` is given as
`aria-invalid={invalid}`, and React writes `"true"` or `"false"`.
A `select` and a `textarea` take `value` and `defaultValue` with nothing to declare: HTML writes their
value inside them (`selected` on an option, the text of a textarea), and React does it from the prop.
An `@attr value` on one of them is refused.
A var and a slot with hyphens are props in camelCase too: `--max-width` is `maxWidth`, the slot
`header-row` is `headerRow`.
A prop named `key` or `ref` is refused: React keeps them for itself. So is one named as a handler
(`@attr data-on-top boolean`, written `onTop`), and two that get the same name: `data-title` and
`title`, an attribute and a slot `title`, `data-size-2` and `data-size2`.
