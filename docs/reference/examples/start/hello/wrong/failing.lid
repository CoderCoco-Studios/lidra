module Failing "Greet someone. The smallest useful program."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, World!"

fn main(terminal: system.Terminal) { terminal.print(greeting("world")) }
