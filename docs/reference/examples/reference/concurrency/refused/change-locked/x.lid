goal X "Try things."

module X for X

fn count() -> Int {
  const seen = Locked(start: 0, why: "Tasks count here.")
  const other = Locked(start: 0, why: "Tasks count here too.")
  seen.change(fn(n) { n + other.value })
  seen.value
}
