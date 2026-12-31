goal Prices "Ask a supplier what things cost."

module Prices for Prices

import price_of, each from js "./supplier.js" for Prices

fn main(terminal: Terminal, clock: Clock) fails JSError {
  const start = clock.now()
  terminal.print(try price_of("tea"))
  const all = try ["milk", "cups", "kettle"].map_together(fn(item) {
    try price_of(item)
  })
  terminal.print(all.join(", "))
  terminal.print("{(clock.now() - start).whole_seconds()} seconds")

  match each(
    items: ["tea"],
    ask: fn(item) { try price_of(item) },
  ) {
    JSError(said) => terminal.print(said)
    answers => terminal.print(answers.join(", "))
  }
}
