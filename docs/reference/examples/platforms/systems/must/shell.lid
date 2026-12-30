goal Shell "Say which zlib this machine has."

module Shell for Shell

import zlibVersion from c "zlib" for Shell

fn main(terminal: Terminal) fails CError {
  terminal.print((try zlibVersion()) else "unknown")
}
