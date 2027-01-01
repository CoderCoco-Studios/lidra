module Words "Turn the words of a line around."

import ArrayDeque from java "java.util"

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

fn run(terminal: system.Terminal) fails JavaError, WrongKind {
  terminal.print(try turned("one two three"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError | WrongKind as problem => system.exit(1, saying: problem.message)
  }
}
