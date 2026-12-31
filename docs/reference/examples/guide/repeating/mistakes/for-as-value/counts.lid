goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  const all = for n in 1 to 3 { n * 2 }
  terminal.print("{all.count}")
}
