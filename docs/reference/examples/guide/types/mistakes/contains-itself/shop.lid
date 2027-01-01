module Shop "Take orders for tea."

type Station {
  name: Text
  next: Station
}

fn main(terminal: system.Terminal) { terminal.print("x") }
