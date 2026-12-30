goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn first(names: List<Text>) -> Text {
  for name in names {
    return name
    const unused = 1
  }
  "none"
}

fn main(terminal: Terminal) { terminal.print(first(["a"])) }
