module Counts "Add up what a tea shop sold."

fn first(names: List<Text>) -> Text {
  for name in names {
    return name
    const unused = 1
  }
  "none"
}

fn main(terminal: system.Terminal) { terminal.print(first(["a"])) }
