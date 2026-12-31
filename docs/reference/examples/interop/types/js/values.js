export const describe = (it) => typeof it === 'object' ? (it === null ? 'null' : it.constructor.name) : typeof it
export const whole = (n) => n
export const big = () => 2 ** 60
export const fraction = () => 2.5
export const half = (n) => n / 2
export const money = (price) => price
export const reversed = (bytes) => Buffer.from(bytes).reverse()
export const nextDay = (date) => new Date(date.getTime() + 86400000)
export const sizes = (words) => Object.fromEntries(words.map((word) => [word, word.length]))
export const swap = ({ firstName, lastName }) => ({ firstName: lastName ?? '', lastName: firstName, extra: 1 })
export const find = (words, start) => words.find((word) => word.startsWith(start))
export const kinds = () => ['a', 2]
export const show = (it) => `${typeof it} ${String(it)}`
