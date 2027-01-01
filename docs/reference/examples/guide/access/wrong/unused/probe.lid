module Probe "Greet."

fn greeting(files: system.Files, name: Text) -> Text { "Hello, {name}." }

fn main(terminal: system.Terminal, files: system.Files) {
  terminal.print(greeting(files, name: "Ann"))
}
