module Shell "Say which zlib this machine has."

import zlibVersion from c "zlib"

fn main(terminal: Terminal) fails CError {
  terminal.print((try zlibVersion()) else "unknown")
}
