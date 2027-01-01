module Order "Add up an order of tea."

import price from Prices

fn total(teas: List<Text>) -> Decimal { teas.map(price).sum() }
test total(["green", "black"]) == 5.50

fn main(terminal: system.Terminal, settings: system.Settings) {
  terminal.print("{total(settings.words)}")
}
