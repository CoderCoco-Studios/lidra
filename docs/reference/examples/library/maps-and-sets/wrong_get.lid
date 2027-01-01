module WrongGet "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const ages = ["Ann": 30]
  const age = ages.get("Ann")
  terminal.print("{age}")
}
