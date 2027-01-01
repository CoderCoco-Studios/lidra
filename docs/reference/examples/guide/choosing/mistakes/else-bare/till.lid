module Till "Take payment for tea."

fn main(terminal: system.Terminal) {
  const cups = 4
  if cups > 3 { terminal.print("tray") } else terminal.print("hand")
}
