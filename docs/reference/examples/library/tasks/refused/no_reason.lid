module NoReason "Show Locked values that the checker refuses."

fn main(terminal: system.Terminal) {
  const hits = Locked(start: 0, why: "")
  const more = Locked(start: 0)
  hits.change(fn(count) { count.quotient(0) })
  hits.change(fn(count) {
    terminal.print("{count}")
    count
  })
  const lines: Queue<system.Terminal> = Queue(limit: 1)
  const all: Queue<Int> = Queue()
  terminal.print("{hits.value} {more.value} {lines.waiting} {all.waiting}")
}
