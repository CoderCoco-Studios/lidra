goal Consts "Show values that are fixed before the program starts."

module Consts for Consts

const vat = 0.2

const prices: Map<Text, Decimal> = ["green": 2.50, "black": 2.00]

const with_vat = prices.values().map(fn(price) { price * (1 + vat) })

const dearest = with_vat.largest() else 0
  choice largest "The dearest tea sets the deposit. The average lost: it changes too often."

fn main(terminal: Terminal) {
  terminal.print("{with_vat.count} teas, deposit {dearest}")
}
