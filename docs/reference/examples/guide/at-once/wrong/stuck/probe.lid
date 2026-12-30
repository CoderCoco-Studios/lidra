goal Probe "Wait for ever."

module Probe for Probe

fn main(terminal: Terminal) {
  const lines: Queue<Text> = Queue(limit: 1)
  for line in lines { terminal.print(line) }
}
