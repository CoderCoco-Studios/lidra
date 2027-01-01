module Counts "Add up what a tea shop sold."

fn main(terminal: system.Terminal) {
  const stock = ["tea": 3, "cake": 12]
  for item in stock { terminal.print(item) }
}
