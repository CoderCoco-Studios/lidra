goal Letters "Make the names in a line stand out."

module Stopping for Letters

import must_compile from go "regexp" for Letters

error Banned(name: Text) "{name} may not be named"

fn shout(line: Text) -> Text fails GoError, Banned {
  const names = try must_compile("@[a-z]+")
  const loud = try names.replace_all_string_func(
    src: line,
    repl: fn(name) {
      if name == "@bo" { fail Banned(name) } else { name.uppercase() }
    },
  )
  "{loud} ({try names.to_text()})"
}

fn main(terminal: Terminal) {
  match shout("hi @ann and @bo") {
    Banned(name) => terminal.print("stopped at {name}")
    GoError(said) => terminal.print(said)
    line => terminal.print(line)
  }
  match shout("hi @ann") {
    Banned(name) => terminal.print("stopped at {name}")
    GoError(said) => terminal.print(said)
    line => terminal.print(line)
  }
}
