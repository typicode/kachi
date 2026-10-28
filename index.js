// Kachi — counts how many times each CSS variable is used.

const VAR_RE = /var\(\s*(--[\w-]+)/g

// Returns { '--name': count }, most used first.
export function countVars(css) {
  const counts = {}
  for (const [, name] of css.matchAll(VAR_RE)) {
    counts[name] = (counts[name] ?? 0) + 1
  }
  return Object.fromEntries(Object.entries(counts).sort((a, b) => b[1] - a[1]))
}
