goal WrongUnpromised "Show a mistake that the checker refuses."

module WrongUnpromised for WrongUnpromised

fn has<T>(items: List<T>, wanted: T) -> Bool {
  for item in items {
    if item == wanted { return true }
  }
  false
}

fn main(terminal: Terminal) {
  if has(items: [1, 2], wanted: 2) { terminal.print("Yes.") }
}
