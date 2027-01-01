module X "Try things."

fn count() -> Int {
  const seen = Locked(start: 0, why: "")
  seen.value
}
