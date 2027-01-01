module Refused "Take a web address apart."

import after from go "time"
import handle from go "net/http"

fn main(terminal: Terminal) fails GoError {
  const soon = try after(1.seconds)
  try handle(pattern: "/", handler: soon)
  terminal.print("done")
}
