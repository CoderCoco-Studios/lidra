goal WrongSet "Show a mistake that the checker refuses."

module WrongSet for WrongSet

fn main(terminal: Terminal) {
  const seen = Set("Ann", "Bo")
  terminal.print("{seen.count}")
}
