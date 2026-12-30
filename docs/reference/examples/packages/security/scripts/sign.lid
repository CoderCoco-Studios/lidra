goal Sign "Write the sign over the door."

module Sign for Sign

import shout, installed from js "shout" for Sign
  access Files

fn main(terminal: Terminal) fails JSError {
  terminal.print(try shout("open"))
  const ran = if try installed() { "ran" } else { "did not run" }
  terminal.print("Its install script {ran}.")
}
