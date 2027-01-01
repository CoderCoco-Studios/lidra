module Numbers "Write a number in Chinese words."

import to_words from js "number-to-chinese-words"

type Written {
  number: Int
  words: Any
}

fn written(number: Int) -> Any fails JSError { try to_words(number) }

fn main(terminal: Terminal) fails JSError {
  const answer = try to_words(3)
  terminal.print(answer)
}
