module Till "Take payment for tea."

fn main(terminal: system.Terminal) {
  const cups = 4
  const word = if cups > 3 { "tray" }
  terminal.print(word)
}
