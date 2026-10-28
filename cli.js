#!/usr/bin/env node
import { readFileSync } from 'node:fs'
import { countVars } from './index.js'

const file = process.argv[2]
if (!file) {
  console.error('Usage: kachi <file.css>')
  process.exit(1)
}

const counts = countVars(readFileSync(file, 'utf8'))
for (const [name, count] of Object.entries(counts)) {
  console.log(`${name}: ${count}`)
}
