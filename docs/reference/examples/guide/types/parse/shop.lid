goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  const typed = "42"
  const number = match Int(typed) {
    n => n
    NotANumber => 0
  }
  terminal.print("{number}")
}
