goal Noprint "Greet someone. The smallest useful program."

module Noprint for Noprint

fn greeting(name: Text) -> Text {
  print("making a greeting")
  "Hello, {name}!"
}
test greeting("world") == "Hello, world!"

fn main(terminal: Terminal) { terminal.print(greeting("world")) }
