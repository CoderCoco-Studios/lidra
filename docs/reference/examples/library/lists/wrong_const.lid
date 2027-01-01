module WrongConst "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const basket = ["tea"]
  basket[0] = "milk"
  terminal.print("{basket.count}")
}
