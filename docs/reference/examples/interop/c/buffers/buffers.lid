goal Buffers "Hand texts and bytes to C."

module Buffers for Buffers

import shout,
  checksum,
  greeting,
  mirrored,
  raised,
  Point from c "text.h" for Buffers

fn main(terminal: Terminal) fails CError {
  terminal.print(try shout("tea"))
  const sum = try checksum("abc".bytes)
  terminal.print("{sum}")
  terminal.print((try greeting(5)).to_hex())
  const at = try mirrored(Point(x: 1.0, y: 2.0))
  terminal.print("{at.x} {at.y}")
  terminal.print("{try raised(0)}")
}
