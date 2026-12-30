goal Race "Show which error a together block gives back."

module Race for Race

error Failed(who: Text) "{who} failed."

fn slow(terminal: Terminal) -> Int fails Failed {
  var sum = 0
  for n in 1 to 30_000_000 { sum += n.remainder(7) }
  terminal.print("first fails, after a long sum of {sum}")
  fail Failed("first")
}

fn quick(terminal: Terminal) -> Int fails Failed {
  terminal.print("second fails at once")
  fail Failed("second")
}

fn waiting(terminal: Terminal, clock: Clock) -> Int {
  clock.wait(2.seconds)
  terminal.print("third is never printed")
  3
}

fn all(terminal: Terminal, clock: Clock) -> Int fails Failed {
  together {
    const first = try slow(terminal)
    const second = try quick(terminal)
    const third = waiting(terminal, clock)
  }
  first + second + third
}

fn main(terminal: Terminal, clock: Clock) {
  match all(terminal, clock) {
    sum => terminal.print("{sum}")
    Failed as problem => terminal.print("The block gave back: {problem.message}")
  }
}
