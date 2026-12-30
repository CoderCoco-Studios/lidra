goal Shop "Take orders for tea."

module Shop for Shop

type Station {
  name: Text
  next: Station
}

fn main(terminal: Terminal) { terminal.print("x") }
