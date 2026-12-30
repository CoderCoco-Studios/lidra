goal Numbers "Write a number in Chinese words."

module Numbers for Numbers

import to_words from js "number-to-chinese-words" for Numbers

type Written {
  number: Int
  words: Any
}

fn written(number: Int) -> Any fails JSError { try to_words(number) }

fn main(terminal: Terminal) fails JSError {
  const answer = try to_words(3)
  terminal.print(answer)
}
