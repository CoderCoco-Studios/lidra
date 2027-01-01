module Numbers "Write a number in Chinese words."

import to_words from js "number-to-chinese-words"

type Written {
  number: Int
  words: Any
}

fn written(number: Int) -> Any fails JSError { try to_words(number) }

fn run(terminal: system.Terminal) fails JSError {
  const answer = try to_words(3)
  terminal.print(answer)
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
