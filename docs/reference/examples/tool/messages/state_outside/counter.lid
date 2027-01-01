app Counter "Count things."
  state count: Int = 0

action more() { count += 1 }

fn reset() { count = 0 }

fn show(counter: Counter) -> Text { "{counter.count}" }

fn main(terminal: system.Terminal) { terminal.print("ready") }
