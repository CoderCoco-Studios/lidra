module Phonebook "Find somebody's number."

const numbers = ["Ann": "555 0101", "Bo": "555 0199"]

fn number(name: Text) -> Option<Text> { numbers[name] }

fn main(terminal: system.Terminal) {
  terminal.print(number("Ann") else "not listed")
  terminal.print(number("Cy") else "not listed")
  if number("Bo") is Some(found) { terminal.print("Bo: {found}") }
  match number("Cy") {
    Some(found) => terminal.print(found)
    None => terminal.print("Nobody called Cy")
  }
}
