module Labels "Print a label for each thing on a shelf."

import each,
  careful,
  keep,
  use_kept,
  later,
  what_was_said from js "./each.js"

error TooLong(word: Text) "{word} is too long for a label"

fn label(word: Text) -> Text fails TooLong {
  if word.characters.count > 6 { fail TooLong(word) }
  "[{word}]"
}

fn run(terminal: system.Terminal, clock: system.Clock) fails JSError {
  const made = try each(
    words: ["tea", "milk"],
    change: fn(word) { "[{word}]" },
  )
  terminal.print(made.join(" "))

  match each(words: ["tea", "porcelain"], change: label) {
    TooLong(word) => terminal.print("stopped at {word}")
    JSError(said) => terminal.print(said)
    all => terminal.print(all.join(" "))
  }

  match careful(words: ["tea", "porcelain"], change: label) {
    TooLong(word) => terminal.print("stopped at {word}")
    JSError(said) => terminal.print(said)
    all => terminal.print(all.join(" "))
  }

  try keep(fn(word) { "<{word}>" })
  terminal.print(try use_kept("kettle"))

  try later(
    change: fn(word) { "ran {word}" },
    ms: 5,
  )
  clock.wait(200.milliseconds)
  terminal.print(try what_was_said())
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
