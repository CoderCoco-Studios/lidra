module Counts "Add up what a tea shop sold."

fn main(terminal: system.Terminal) {
  for n in [1, 2] {
    const doubled = [1].map(fn(m) {
      if m > n { break }
      m
    })
    terminal.print("{doubled.count}")
  }
}
