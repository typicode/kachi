# kachi

Count how many times each CSS variable is used. Zero dependencies.

```sh
npm install kachi
```

## CLI

```sh
npx kachi style.css
# --color: 3
# --gap: 3
# --bg: 1
```

## API

```js
import { countVars } from 'kachi'

countVars('a { color: var(--color); margin: var(--gap) var(--gap) }')
// { '--gap': 2, '--color': 1 }
```

Only `var(--name)` usages are counted, declarations like `--name: red` are not. Results are sorted from most to least used.

## License

MIT
