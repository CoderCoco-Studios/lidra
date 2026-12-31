goal Crash "Show that a bug in an action leaves the state alone."

app Crash for Crash
  state numbers: List<Int> = [1, 2, 3]

error NotUnderstood "Type: drop or first."

action drop() { numbers = numbers.drop(1) }

action first() {
  const head = numbers[0] else bug "The list is never empty here."
  numbers = [head]
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "drop" => drop()
    "first" => first()
    _ => fail NotUnderstood
  }
}

fn show(crash: Crash) -> Text { "{crash.numbers.count} left" }

fn main(terminal: Terminal) { terminal.run(read, show) }
