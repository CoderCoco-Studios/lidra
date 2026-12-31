goal X "Try things."

module X for X

fn count(terminal: Terminal) -> Int {
  const seen = Locked(start: 0, why: "Tasks count here.")
  seen.change(fn(n) {
    terminal.print("{n}")
    n + 1
  })
  seen.value
}
