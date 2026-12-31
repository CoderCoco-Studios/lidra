goal Failing "Greet someone. The smallest useful program."

module Failing for Failing

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, World!"

fn main(terminal: Terminal) { terminal.print(greeting("world")) }
