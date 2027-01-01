app Counter "Count the people who come through a door."
  state count: Int = 0

action enter() { count += 1 }

fn label() -> Text { "Inside: {count}" }

fn main(terminal: system.Terminal) { terminal.print(label()) }
