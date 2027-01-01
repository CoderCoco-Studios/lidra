module Buffers "Hand texts and bytes to C."

import shout,
  checksum,
  greeting,
  mirrored,
  raised,
  Point from c "text.h"

fn run(terminal: system.Terminal) fails CError {
  terminal.print(try shout("tea"))
  const sum = try checksum("abc".bytes)
  terminal.print("{sum}")
  terminal.print((try greeting(5)).to_hex())
  const at = try mirrored(Point(x: 1.0, y: 2.0))
  terminal.print("{at.x} {at.y}")
  terminal.print("{try raised(0)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
