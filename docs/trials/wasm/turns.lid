module Turns "See tasks take turns."

fn slow(clock: system.Clock, name: Text) -> Text {
  clock.wait(300.milliseconds)
  name
}

fn main(terminal: system.Terminal, clock: system.Clock) {
  const start = clock.now()
  together {
    const a = slow(clock, name: "a")
    const b = slow(clock, name: "b")
    const c = slow(clock, name: "c")
  }
  terminal.print("{a}{b}{c} took {(clock.now() - start).in_seconds()}")
  match clock.within(limit: 100.milliseconds, do: fn() { slow(clock, name: "late") }) {
    it => terminal.print(it)
    TooSlow => terminal.print("too slow after {(clock.now() - start).in_seconds()}")
  }
}
