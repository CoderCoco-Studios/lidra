module Numbers "Write a number in Chinese words."
  rule third "3 is written 三."

import to_words, to_ordinal from js "number-to-chinese-words"

fn written(number: Int) -> Text fails JSError, WrongKind {
  const answer = try to_words(number)
  try Any.read(answer)
}

fn place(number: Int) -> Text fails JSError, WrongKind {
  const answer = try to_ordinal(number)
  try Any.read(answer)
}

fn run(terminal: system.Terminal) fails JSError, WrongKind {
  terminal.print(try written(3))
  terminal.print(try place(3))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError | WrongKind as problem => system.exit(1, saying: problem.message)
  }
}

test third: written(3) == "三"

test place(3) == "第3"
