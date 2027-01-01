module Refused "Take a web address apart."

import after from go "time"
import handle from go "net/http"

fn run(terminal: system.Terminal) fails GoError {
  const soon = try after(1.seconds)
  try handle(pattern: "/", handler: soon)
  terminal.print("done")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
