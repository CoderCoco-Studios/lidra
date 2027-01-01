module Roots "Show a bug in a call to the library."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const given = settings.words.count - 4.0
  terminal.print("{given.sqrt()}")
}
