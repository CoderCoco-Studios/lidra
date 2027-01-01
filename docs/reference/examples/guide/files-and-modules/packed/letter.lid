module Letter "Say how large the shop's logo is."

import logo from file "logo.svg"

fn main(terminal: system.Terminal) {
  terminal.print("{logo.name}: {logo.bytes.count} bytes")
}
