module WrongValue "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  var ages = ["Ann": 30]
  ages["Bo"] = "thirty"
  terminal.print("{ages.count}")
}
