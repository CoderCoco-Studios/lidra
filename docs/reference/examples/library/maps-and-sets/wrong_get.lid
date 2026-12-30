goal WrongGet "Show a mistake that the checker refuses."

module WrongGet for WrongGet

fn main(terminal: Terminal) {
  const ages = ["Ann": 30]
  const age = ages.get("Ann")
  terminal.print("{age}")
}
