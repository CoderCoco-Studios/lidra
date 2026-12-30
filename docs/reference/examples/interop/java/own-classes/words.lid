goal Words "Turn the words of a line around."

module Words for Words

import ArrayDeque from java "java.util" for Words

fn turned(line: Text) -> Text fails JavaError, WrongKind {
  const stack = try ArrayDeque()
  for word in line.split(" ") { try stack.push(word) }
  var words: List<Text> = []
  while not (try stack.is_empty()) {
    const word: Text = try Any.read(stack.pop())
    words = words.add(word)
  }
  words.join(" ")
}

fn main(terminal: Terminal) fails JavaError, WrongKind {
  terminal.print(try turned("one two three"))
}
