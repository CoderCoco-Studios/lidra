export function each(words, change) { return words.map((word) => change(word)) }

export function careful(words, change) {
  return words.map((word) => { try { return change(word) } catch (error) { return `(${error.message})` } })
}

let kept
export function keep(change) { kept = change }
export function useKept(word) { return kept(word) }

let said = 'nothing yet'
export function later(change, ms) {
  setTimeout(() => { try { said = change('late') } catch (error) { said = error.message } }, ms)
}
export function whatWasSaid() { return said }
