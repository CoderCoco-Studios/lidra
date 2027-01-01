module WrongUnpromised "Show a mistake that the checker refuses."

fn has<T>(items: List<T>, wanted: T) -> Bool {
  for item in items {
    if item == wanted { return true }
  }
  false
}

fn main(terminal: system.Terminal) {
  if has(items: [1, 2], wanted: 2) { terminal.print("Yes.") }
}
