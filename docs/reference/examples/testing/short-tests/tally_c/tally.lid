goal Tally "Count things in the terminal, one line at a time."
  rule never_negative "The count never goes below zero."
  rule says_so "A line that is not understood gets a message, and the count stays."

app Tally for Tally
  state count: Int = 0

error NotUnderstood "Type: more, less or reset."

action more() { count += 1 }

action less()
  keeps never_negative
{
  if count > 0 { count -= 1 }
}

action reset() { count = 0 }

fn read(line: Text) -> Action fails NotUnderstood
  keeps says_so
{
  match line {
    "more" => more()
    "less" => less()
    "reset" => reset()
    _ => fail NotUnderstood
  }
}

fn show(tally: Tally) -> Text { "Count: {tally.count}" }

fn main(terminal: Terminal) { terminal.run(read, show) }

test after [more(), more()] count == 2
test never_negative: after [more(), less(), less()] count == 0
test typing ["more", "more", "less"] shows ["Count: 1", "Count: 2", "Count: 1"]
test says_so: typing ["more", "fewer"] shows [
  "Count: 1",
  "Type: more, less or reset.",
]
test {
  const start = Tally(count: 5)
  show(start) == "Count: 6"
  show(Tally()) == "Count: 0"
}
