goal Order "Show the order in which values are worked out."

module Order for Order

fn say(terminal: Terminal, what: Text, n: Int) -> Int {
  terminal.print(what)
  n
}

fn add(a: Int, b: Int, c: Int) -> Int { a + b + c }

fn main(terminal: Terminal) {
  const total = add(
    a: say(terminal, what: "first value", n: 1),
    b: say(terminal, what: "second value", n: 2),
    c: say(terminal, what: "third value", n: 3),
  )
  const sum = say(terminal, what: "left", n: 1) + say(terminal, what: "middle", n: 2) * say(terminal, what: "right", n: 3)
  const items = [say(terminal, what: "item 0", n: 1), say(terminal, what: "item 1", n: 2)]
  const short = false and say(terminal, what: "never printed", n: 1) == 1
  const there = Some(1) else say(terminal, what: "never printed", n: 1)
  terminal.print("{total} {sum} {items.count} {there}")
  if not short { terminal.print("done") }
}
