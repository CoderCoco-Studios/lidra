goal Finished "Show a put after finish."

module Finished for Finished

fn main(terminal: Terminal) {
  const line: Queue<Int> = Queue(limit: 2)
  line.put(1)
  line.finish()
  line.put(2)
  terminal.print("{line.waiting}")
}
