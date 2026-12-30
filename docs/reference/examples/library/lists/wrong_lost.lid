goal WrongLost "Show a mistake that the checker refuses."

module WrongLost for WrongLost

fn main(terminal: Terminal) {
  var basket = ["tea"]
  basket.add("milk")
  basket = basket.add("jam")
  terminal.print("{basket.count}")
}
