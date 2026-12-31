goal Shop "Take a share off a price."
module Shop for Shop
fn off(price: Int,share: Int) -> Int {
      price - (price * share).quotient(100) }
test off(price: 200, share: 50) == 100
fn main(terminal: Terminal) { terminal.print("{off(price: 200, share: 50)}") }
