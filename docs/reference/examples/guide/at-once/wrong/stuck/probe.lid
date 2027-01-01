module Probe "Wait for ever."

fn main(terminal: Terminal) {
  const lines: Queue<Text> = Queue(limit: 1)
  for line in lines { terminal.print(line) }
}
