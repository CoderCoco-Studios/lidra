module Stuck "Show a program in which every task waits on a queue."

fn main(terminal: system.Terminal) {
  const found: Queue<Int> = Queue(limit: 1)
  found.put(1)
  found.put(2)
  terminal.print("never printed")
}
