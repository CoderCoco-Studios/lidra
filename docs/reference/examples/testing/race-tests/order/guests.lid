goal Guests "Write down who came in, whoever came first."

module Guests for Guests

fn door() -> Locked<List<Text>> {
  Locked(start: [], why: "Both doors write to it.")
}

test {
  const came = door()
  together {
    came.change(fn(all) { all.add("Ana") })
    came.change(fn(all) { all.add("Ben") })
  }
  came.value.sorted() == ["Ana", "Ben"]
}

fn main(terminal: Terminal) { terminal.print("{door().value.count}") }
