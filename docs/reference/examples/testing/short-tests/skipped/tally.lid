goal Tally "Count things in the terminal, one line at a time."
  rule never_negative "The count never goes below zero."

app Tally for Tally
  state count: Int = 0

action more() { count += 1 }

action less()
  keeps never_negative
{
  if count > 0 { count -= 1 }
}

fn chime(terminal: Terminal)
  untested "Only a person can hear the bell."
{
  terminal.print("\u{7}")
}

fn show(tally: Tally) -> Text { "Count: {tally.count}" }

fn main(terminal: Terminal) {
  chime(terminal)
  terminal.print(show(Tally()))
}

test after [more(), more()] count == 2
test never_negative skipped "The floor moves to -10 next week.": after [
  less(),
] count == 0
test skipped "Waits for the new wording." { show(Tally()) == "Nothing yet" }
