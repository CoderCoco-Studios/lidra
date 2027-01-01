module Shop "Take orders for tea."

fn main(terminal: system.Terminal) {
  const typed = "42"
  const number = match Int(typed) {
    n => n
    NotANumber => 0
  }
  terminal.print("{number}")
}
