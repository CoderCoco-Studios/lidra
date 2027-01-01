module X "Try things."

fn count(terminal: system.Terminal) -> Int {
  const seen = Locked(start: 0, why: "Tasks count here.")
  seen.change(fn(n) {
    terminal.print("{n}")
    n + 1
  })
  seen.value
}
