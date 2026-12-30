goal Share "Split a bill between the people at a table."

module Share for Share

fn share(bill: Decimal, people: Int) -> Decimal fails DivideByZero {
  const each = try bill / people
  each.round(2)
}
test share(bill: 100, people: 3) == 33.33
test share(bill: 100, people: 0) fails DivideByZero

fn main(terminal: Terminal) {
  for people in [4, 3, 0] {
    const line = match share(bill: 100, people) {
      each => "{people} people pay {each.to_text(places: 2)} each."
      DivideByZero as problem => "{people} people: {problem.message}"
    }
    terminal.print(line)
  }
}
