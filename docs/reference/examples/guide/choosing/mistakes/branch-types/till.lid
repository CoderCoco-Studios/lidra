module Till "Take payment for tea."

fn main(terminal: system.Terminal) {
  const n = 3
  const word = match n {
    0 => "none"
    _ => n
  }
  terminal.print("{word}")
}
