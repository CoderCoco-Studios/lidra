goal Till "Take payment for tea."

module Till for Till

fn main(terminal: Terminal) {
  const cups = 4
  const word = if cups > 3 { "tray" }
  terminal.print(word)
}
