goal Tool "Say why a command was refused."

module Tool for Tool

import UsageError from java "com.github.ajalt.clikt:clikt-core-jvm" for Tool

fn main(terminal: Terminal) fails JavaError {
  const refused = try UsageError(message: "no such file", status_code: 2)
  terminal.print(
    "{try refused.get_message()} ({try refused.get_status_code()})",
  )
}
