module Race "Show which error a together block gives back."

error Failed(who: Text) "{who} failed."

fn slow(terminal: system.Terminal) -> Int fails Failed {
  var sum = 0
  for n in 1 to 30_000_000 { sum += n.remainder(7) }
  terminal.print("first fails, after a long sum of {sum}")
  fail Failed("first")
}

fn quick(terminal: system.Terminal) -> Int fails Failed {
  terminal.print("second fails at once")
  fail Failed("second")
}

fn waiting(terminal: system.Terminal, clock: system.Clock) -> Int {
  clock.wait(2.seconds)
  terminal.print("third is never printed")
  3
}

fn all(terminal: system.Terminal, clock: system.Clock) -> Int fails Failed {
  together {
    const first = try slow(terminal)
    const second = try quick(terminal)
    const third = waiting(terminal, clock)
  }
  first + second + third
}

fn main(terminal: system.Terminal, clock: system.Clock) {
  match all(terminal, clock) {
    sum => terminal.print("{sum}")
    Failed as problem => terminal.print("The block gave back: {problem.message}")
  }
}
