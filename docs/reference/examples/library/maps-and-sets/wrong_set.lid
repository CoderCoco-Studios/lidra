module WrongSet "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const seen = Set("Ann", "Bo")
  terminal.print("{seen.count}")
}
