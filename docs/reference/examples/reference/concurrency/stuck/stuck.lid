module Stuck "Show a program whose tasks all wait."

fn main(terminal: system.Terminal) {
  const line: Queue<Int> = Queue(limit: 1)
  var sum = 0
  for number in line { sum += number }
  terminal.print("{sum}")
}
