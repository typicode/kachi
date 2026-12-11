# CSS

```
kachi css design > design.css
```

The stylesheet a page loads: every file in one, in three layers, so that a component wins over
the base whatever the selectors weigh. Nothing is written when there is an error.

```css
@layer kachi.tokens, kachi.base, kachi.components;

@layer kachi.tokens {
  :root { --space-sm: 8px; }
}

@layer kachi.base {
  body { margin: 0; }
}

@layer kachi.components {
  span[data-component="badge"] { … }
}
```
