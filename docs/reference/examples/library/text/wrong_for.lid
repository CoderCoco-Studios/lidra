module WrongFor "Show a mistake that the checker refuses."

fn main(terminal: Terminal) {
  for letter in "tea" { terminal.print(letter) }
}
