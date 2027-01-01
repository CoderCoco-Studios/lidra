module X "Try things."

fn make() -> Int {
  const line: Queue<fn(Int) -> Int> = Queue(limit: 2)
  line.waiting
}
