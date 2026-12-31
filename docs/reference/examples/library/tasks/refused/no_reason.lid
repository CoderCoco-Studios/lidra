goal NoReason "Show Locked values that the checker refuses."

module NoReason for NoReason

fn main(terminal: Terminal) {
  const hits = Locked(start: 0, why: "")
  const more = Locked(start: 0)
  hits.change(fn(count) { count.quotient(0) })
  hits.change(fn(count) {
    terminal.print("{count}")
    count
  })
  const lines: Queue<Terminal> = Queue(limit: 1)
  const all: Queue<Int> = Queue()
  terminal.print("{hits.value} {more.value} {lines.waiting} {all.waiting}")
}
