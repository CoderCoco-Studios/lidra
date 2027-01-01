module Shop "Take a share off a price."
fn off(price: Int,share: Int) -> Int {
      price - (price * share).quotient(100) }
test off(price: 200, share: 50) == 100
fn main(terminal: system.Terminal) { terminal.print("{off(price: 200, share: 50)}") }
