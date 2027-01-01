module WrongPush "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  var basket = ["tea"]
  basket = basket.push("milk")
  terminal.print("{basket.length}")
}
