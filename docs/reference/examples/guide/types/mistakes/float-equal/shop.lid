module Shop "Take orders for tea."

fn main(terminal: system.Terminal) {
  const a: Float = 0.1
  const b: Float = 0.2
  terminal.print(if a + b == 0.3 { "same" } else { "different" })
}
