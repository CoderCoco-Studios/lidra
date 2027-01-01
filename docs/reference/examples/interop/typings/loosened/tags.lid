module Tags "Mark a word as a tag."

import tag from js "./tag.js"

fn run(terminal: system.Terminal) fails JSError { terminal.print(try tag(7)) }

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
