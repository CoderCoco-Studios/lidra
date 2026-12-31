goal Shop "Take orders for tea."

module Shop for Shop

fn main(terminal: Terminal) {
  const a: Float = 0.1
  const b: Float = 0.2
  terminal.print(if a + b == 0.3 { "same" } else { "different" })
}
