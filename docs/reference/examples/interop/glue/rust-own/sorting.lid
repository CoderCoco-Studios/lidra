goal Words "Change each word of a line."

module Sorting for Words

import sorted from rust "words.rs" for Words
  together

fn main(terminal: Terminal) fails RustError {
  const longest_first = try sorted(
    words: ["fig", "banana", "pear"],
    by: fn(a, b) { b.characters.count - a.characters.count },
  )
  terminal.print(longest_first.join(" "))
}
