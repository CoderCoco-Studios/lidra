module Words "Change each word of a line."

import Counter, sorted from rust "words.rs"

error Rude(word: Text) "{word} is rude"

fn polite(word: Text) -> Text fails Rude {
  if word == "darn" { fail Rude(word) }
  word.uppercase()
}

fn run(terminal: system.Terminal) fails RustError {
  const longest_first = try sorted(
    words: ["fig", "banana", "pear"],
    by: fn(a, b) { b.characters.count - a.characters.count },
  )
  terminal.print(longest_first.join(" "))

  const counter = try Counter.new()
  terminal.print(try counter.each(
    text: "tea for two",
    by: fn(word) { word.uppercase() },
  ))

  match counter.each_checked(text: "oh darn it", by: polite) {
    Rude(word) => terminal.print("let through: {word}")
    RustError(name, said) => terminal.print("{name}: {said}")
    line => terminal.print(line)
  }
  terminal.print("seen {try counter.seen()}")

  match counter.each(text: "oh darn it", by: polite) {
    Rude(word) => terminal.print("stopped: {word}")
    RustError(name, said) => terminal.print("{name}: {said}")
    line => terminal.print(line)
  }
  match counter.seen() {
    RustError(name, said) => terminal.print("{name}: {said}")
    seen => terminal.print("seen {seen}")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
