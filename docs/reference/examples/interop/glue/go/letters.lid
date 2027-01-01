module Letters "Make the names in a line stand out."
  rule shout "A name after an @ is written in capitals."

import must_compile from go "regexp"

fn shout(line: Text) -> Text fails GoError {
  const names = try must_compile("@[a-z]+")
  try names.replace_all_string_func(
    src: line,
    repl: fn(name) { name.uppercase() },
  )
}

fn run(terminal: system.Terminal) fails GoError {
  terminal.print(try shout("hi @ann and @bo"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

test shout: shout("hi @ann and @bo") == "hi @ANN and @BO"
