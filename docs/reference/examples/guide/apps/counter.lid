goal Counter "Count the people who come through a door."
  rule not_below_zero "The count never goes below zero."

app Counter for Counter
  state count: Int = 0

error AtZero "It is already zero."
error NotUnderstood "Type: in or out."

action enter() { count += 1 }

action leave() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "in" => enter()
    "out" => leave()
    _ => fail NotUnderstood
  }
}

fn show(counter: Counter) -> Text { "Inside: {counter.count}" }

fn main(terminal: Terminal) { terminal.run(read, show) }

test after [enter(), enter(), leave()] count == 1
test not_below_zero: typing ["out", "in"] shows [
  "It is already zero.",
  "Inside: 1",
]
