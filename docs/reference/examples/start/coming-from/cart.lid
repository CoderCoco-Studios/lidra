goal Cart "Add up a shopping cart to the cent."
  rule to_the_cent "A total is exact: ten items at 0.10 cost 1."

module Cart for Cart

type Line {
  name: Text
  price: Decimal
  count: Int
}

fn total(lines: List<Line>, discount: Decimal = 0) -> Decimal
  keeps to_the_cent
{
  const full = lines.map(fn(line) { line.price * line.count }).sum()
  full - full * discount
}
test to_the_cent: total([Line(name: "sweet", price: 0.10, count: 10)]) == 1

fn boxes(count: Int, in_each: Int) -> Int {
  if in_each < 1 { return 0 }
  count.quotient(in_each)
}
test boxes(count: 7, in_each: 2) == 3

fn main(terminal: Terminal) {
  const lines = [
    Line(name: "tea", price: 2.50, count: 3),
    Line(name: "sweet", price: 0.10, count: 3),
  ]
  const names = lines.filter(fn(line) { line.count > 1 })
    .map(fn(line) { line.name.uppercase() })
  terminal.print(names.join(", "))
  terminal.print("{total(lines)}")
  terminal.print("{total(lines, discount: 0.5)}")
}
