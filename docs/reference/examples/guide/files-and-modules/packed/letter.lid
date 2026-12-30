goal Letter "Say how large the shop's logo is."

module Letter for Letter

import logo from file "logo.svg"

fn main(terminal: Terminal) {
  terminal.print("{logo.name}: {logo.bytes.count} bytes")
}
