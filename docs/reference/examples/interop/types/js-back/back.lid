goal Back "Show what JavaScript values become in Lidra."

module Back for Back

import huge,
  too_big,
  names,
  stock,
  nothing,
  ratio,
  part from js "./back.js" for Back

fn main(terminal: Terminal) fails JSError {
  terminal.print("{try huge()}")
  match too_big() {
    JSError(said) => terminal.print(said)
    number => terminal.print("{number}")
  }
  terminal.print("{(try names()).count} names")
  const kept = try stock()
  const tea = kept["tea"] else 0
  terminal.print("{tea} tea")
  terminal.print((try nothing()) else "nothing")
  terminal.print("{try ratio()}")
  match part() {
    JSError(said) => terminal.print(said)
    number => terminal.print("{number}")
  }
}
