goal Small "Show how the small number types calculate and store."

module Small for Small

fn brighter(level: UInt8, by: UInt8) -> UInt8 { (level + by).clamp() }
test brighter(level: 200, by: 100) == 255

fn exact(level: UInt8, by: UInt8) -> UInt8 fails TooBig {
  try UInt8(level + by)
}
test exact(level: 200, by: 100) fails TooBig
test exact(level: 200, by: 50) == 250

fn main(terminal: Terminal) {
  const level: UInt8 = 200
  const more: UInt8 = 100
  const sum = level + more
  terminal.print("200 + 100 as an Int: {sum}")
  terminal.print("Clamped to a UInt8: {brighter(level, by: more)}")
  const stored = match exact(level, by: more) {
    n => "{n}"
    TooBig as problem => problem.message
  }
  terminal.print("Made into a UInt8: {stored}")
  const pixels: List<UInt8> = [255, 128, 0]
  terminal.print("Sum of a List<UInt8>: {pixels.sum()}")
}
