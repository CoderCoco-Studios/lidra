goal WrongConst "Show a mistake that the checker refuses."

module WrongConst for WrongConst

fn main(terminal: Terminal) {
  const basket = ["tea"]
  basket[0] = "milk"
  terminal.print("{basket.count}")
}
