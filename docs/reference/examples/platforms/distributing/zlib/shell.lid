module Shell "Say which zlib this machine has."

import zlibVersion from c "zlib"

fn run(terminal: system.Terminal) fails CError {
  terminal.print((try zlibVersion()) else "unknown")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
