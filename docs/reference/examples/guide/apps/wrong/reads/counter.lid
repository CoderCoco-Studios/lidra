goal Counter "Count the people who come through a door."

app Counter for Counter
  state count: Int = 0

action enter() { count += 1 }

fn label() -> Text { "Inside: {count}" }

fn main(terminal: Terminal) { terminal.print(label()) }
