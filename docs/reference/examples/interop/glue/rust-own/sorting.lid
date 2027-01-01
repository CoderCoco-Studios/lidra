module Sorting "Change each word of a line."

import sorted from rust "words.rs"
  together

fn run(terminal: system.Terminal) fails RustError {
  const longest_first = try sorted(
    words: ["fig", "banana", "pear"],
    by: fn(a, b) { b.characters.count - a.characters.count },
  )
  terminal.print(longest_first.join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
