goal WrongUnion "Show a mistake that the checker refuses."

module WrongUnion for WrongUnion

fn main(terminal: Terminal) {
  const odd = Set([1, 3])
  const even = Set([2, 4])
  terminal.print("{odd.union(even).count}")
}
