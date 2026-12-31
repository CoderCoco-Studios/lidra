goal Letters "Make the names in a line stand out."
  rule shout "A name after an @ is written in capitals."

module Letters for Letters

import must_compile from go "regexp" for Letters

fn shout(line: Text) -> Text fails GoError {
  const names = try must_compile("@[a-z]+")
  try names.replace_all_string_func(
    src: line,
    repl: fn(name) { name.uppercase() },
  )
}

fn main(terminal: Terminal) fails GoError {
  terminal.print(try shout("hi @ann and @bo"))
}

test shout: shout("hi @ann and @bo") == "hi @ANN and @BO"
