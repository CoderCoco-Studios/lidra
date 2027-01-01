module Tool "Say why a command was refused."

import UsageError from java "com.github.ajalt.clikt:clikt-core-jvm"

fn run(terminal: system.Terminal) fails JavaError {
  const refused = try UsageError(message: "no such file", status_code: 2)
  terminal.print(
    "{try refused.get_message()} ({try refused.get_status_code()})",
  )
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
