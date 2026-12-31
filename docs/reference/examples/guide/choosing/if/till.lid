goal Till "Take payment for tea."

module Till for Till

fn size(cups: Int) -> Text {
  if cups <= 0 {
    "none"
  } else if cups == 1 {
    "one"
  } else if cups < 6 {
    "a few"
  } else {
    "a tray"
  }
}

fn main(terminal: Terminal) {
  const cups = 4
  if cups > 3 { terminal.print("Bring a tray") }
  terminal.print(size(cups))
  terminal.print(size(0))
}
