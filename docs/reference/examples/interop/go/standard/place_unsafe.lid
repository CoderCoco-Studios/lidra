module PlaceUnsafe "Take a web address apart."

import fields from go "strings"
  unsafe "Every key press splits a line."

fn run(terminal: system.Terminal) fails GoError {
  terminal.print((try fields(" green   tea ")).join("+"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
