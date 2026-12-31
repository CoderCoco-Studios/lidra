goal X "Try things."

module X for X

fn count(parts: Int) -> Int {
  const seen = Locked(start: 12, why: "Every task divides here.")
  seen.change(fn(n) { try n.quotient(parts) })
  seen.value
}
