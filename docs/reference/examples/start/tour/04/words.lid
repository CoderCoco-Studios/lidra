module Words "Show what a text can do."

fn main(terminal: system.Terminal) {
  const name = "Ada Lovelace"
  terminal.print("{name} has {name.characters.count} characters")
  terminal.print(name.uppercase())
  terminal.print(name.words().join(" and "))
  terminal.print("Half of 9 is {9 / 2}, and a brace is \{")
}
