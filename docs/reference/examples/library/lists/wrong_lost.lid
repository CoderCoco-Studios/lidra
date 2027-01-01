module WrongLost "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  var basket = ["tea"]
  basket.add("milk")
  basket = basket.add("jam")
  terminal.print("{basket.count}")
}
