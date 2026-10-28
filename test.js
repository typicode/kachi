import { test } from 'node:test'
import assert from 'node:assert/strict'
import { countVars } from './index.js'

test('countVars', () => {
  const css = `
    :root { --color: red; --gap: 4px; }
    a { color: var(--color); margin: var( --gap ) var(--gap); }
    b { border: 1px solid var(--color, blue); padding: var(--gap); }
    c { background: var(--bg, var(--color)); }
  `
  assert.deepEqual(countVars(css), { '--color': 3, '--gap': 3, '--bg': 1 })
})

test('countVars returns an empty object when there are no vars', () => {
  assert.deepEqual(countVars('a { color: red }'), {})
})
