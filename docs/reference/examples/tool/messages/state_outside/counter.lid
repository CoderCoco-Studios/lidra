goal Counter "Count things."

app Counter for Counter
  state count: Int = 0

action more() { count += 1 }

fn reset() { count = 0 }

fn show(counter: Counter) -> Text { "{counter.count}" }

fn main(terminal: Terminal) { terminal.print("ready") }
