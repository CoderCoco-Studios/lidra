goal Links "Take a web address apart."

module Refused for Links

import after from go "time" for Links
import handle from go "net/http" for Links

fn main(terminal: Terminal) fails GoError {
  const soon = try after(1.seconds)
  try handle(pattern: "/", handler: soon)
  terminal.print("done")
}
