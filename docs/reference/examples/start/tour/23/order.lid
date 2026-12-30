goal Order "Add up an order of tea."

module Order for Order

import price from Prices

fn total(teas: List<Text>) -> Decimal { teas.map(price).sum() }
test total(["green", "black"]) == 5.50

fn main(terminal: Terminal, settings: Settings) {
  terminal.print("{total(settings.words)}")
}
