goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  for n in [1, 2] {
    const doubled = [1].map(fn(m) {
      if m > n { break }
      m
    })
    terminal.print("{doubled.count}")
  }
}
