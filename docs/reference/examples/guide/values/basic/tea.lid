module Tea "Tell people what their tea costs."

const vat = 0.2

fn main(terminal: system.Terminal) {
  const tea = 2.50
  var total = 0
  total += 1
  const price: Decimal = tea * total * (1 + vat)
  terminal.print("{price}")
  terminal.print("{total} {vat} {tea}")
}
