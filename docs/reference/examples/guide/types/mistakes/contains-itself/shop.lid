module Shop "Take orders for tea."

type Station {
  name: Text
  next: Station
}

fn main(terminal: Terminal) { terminal.print("x") }
