module Hello "Greet someone. The smallest useful program."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, World!"

fn main(terminal: Terminal) { terminal.print(greeting(42)) }
