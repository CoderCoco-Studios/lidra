goal Hello "Greet someone."

module Hello for Hello

fn main(terminal: Terminal) {
  const files = Files.mock()
  terminal.print("Hello")
}
