goal Probe "Greet."

module Probe for Probe

fn greeting(files: Files, name: Text) -> Text { "Hello, {name}." }

fn main(terminal: Terminal, files: Files) {
  terminal.print(greeting(files, name: "Ann"))
}
