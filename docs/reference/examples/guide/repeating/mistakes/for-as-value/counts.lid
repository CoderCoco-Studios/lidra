module Counts "Add up what a tea shop sold."

fn main(terminal: system.Terminal) {
  const all = for n in 1 to 3 { n * 2 }
  terminal.print("{all.count}")
}
