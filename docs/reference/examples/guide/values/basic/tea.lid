goal Tea "Tell people what their tea costs."

module Tea for Tea

const vat = 0.2

fn main(terminal: Terminal) {
  const tea = 2.50
  var total = 0
  total += 1
  const price: Decimal = tea * total * (1 + vat)
  terminal.print("{price}")
  terminal.print("{total} {vat} {tea}")
}
