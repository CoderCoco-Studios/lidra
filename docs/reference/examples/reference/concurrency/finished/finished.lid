module Finished "Show a put after finish."

fn main(terminal: system.Terminal) {
  const line: Queue<Int> = Queue(limit: 2)
  line.put(1)
  line.finish()
  line.put(2)
  terminal.print("{line.waiting}")
}
