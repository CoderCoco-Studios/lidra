goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  const stock = ["tea": 3, "cake": 12]
  for item in stock { terminal.print(item) }
}
