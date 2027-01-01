module AfterFinish "Show a put after finish."

fn main(terminal: system.Terminal) {
  const found: Queue<Int> = Queue(limit: 2)
  found.put(1)
  found.finish()
  for item in found { terminal.print("{item}") }
  found.put(2)
}
