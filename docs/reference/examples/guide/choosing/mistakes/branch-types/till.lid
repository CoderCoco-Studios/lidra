goal Till "Take payment for tea."

module Till for Till

fn main(terminal: Terminal) {
  const n = 3
  const word = match n {
    0 => "none"
    _ => n
  }
  terminal.print("{word}")
}
