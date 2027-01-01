module Names "Name a file without its folder."
  rule short "Only the last part is left."

import basename from js "node:path"

fn name_of(path: Text) -> Text fails JSError { try basename(path) }

fn main(terminal: Terminal) fails JSError {
  terminal.print(try name_of("photos/cat.png"))
}

test short: name_of("photos/cat.png") == "cat.png"
