module Shop "Take orders for tea."

fn main(terminal: Terminal, settings: Settings) fails TooBig {
  const count = settings.words.count + 300
  const small = try UInt8(count)
  terminal.print("{small}")
}
