/** Answers after a second, as a supplier's server would. */
export function priceOf(item) {
  return new Promise((done) => setTimeout(() => done(`${item}: 4.50`), 1000))
}

export function each(items, ask) { return items.map((item) => ask(item)) }
