module Names "Name a file without its folder."
  rule short "Only the last part is left."

import basename from js "node:path"

fn name_of(path: Text) -> Text fails JSError { try basename(path) }

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name_of("photos/cat.png"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test short: name_of("photos/cat.png") == "cat.png"
