goal Orders "Reserve what a customer orders, and say so when the stock runs out."
  rule sold_out "An order for more than the stock has fails with SoldOut."

module Orders for Orders

import reserve from js "./stock.js" for Orders
  access none
  error E_SOLD_OUT as SoldOut

error SoldOut(why: Text) "Sold out: {why}."

fn order(item: Text, amount: Int) -> Text fails SoldOut, JSError {
  try reserve(item, amount)
}

fn main(terminal: Terminal) {
  match order(item: "kettles", amount: 5) {
    SoldOut as it => terminal.print(it.message)
    JSError(said) => terminal.print("something else went wrong: {said}")
    done => terminal.print(done)
  }
}

test sold_out: order(item: "kettles", amount: 5) fails SoldOut
