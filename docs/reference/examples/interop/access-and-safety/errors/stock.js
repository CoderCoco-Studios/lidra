let asked = 0

export function count() { return ++asked }

export function reserve(item, amount) {
  if (amount > 3) throw Object.assign(new RangeError(`only 3 ${item} left`), { code: 'E_SOLD_OUT' })
  return `${amount} ${item} reserved`
}

export function shutDown() { process.exit(3) }
