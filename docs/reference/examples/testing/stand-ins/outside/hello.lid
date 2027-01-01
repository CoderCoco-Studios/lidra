module Hello "Greet someone."

fn main(terminal: system.Terminal) {
  const files = system.Files.mock()
  terminal.print("Hello")
}
