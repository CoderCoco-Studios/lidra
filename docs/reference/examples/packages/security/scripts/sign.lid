module Sign "Write the sign over the door."

import shout, installed from js "shout"
  access Files

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try shout("open"))
  const ran = if try installed() { "ran" } else { "did not run" }
  terminal.print("Its install script {ran}.")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
