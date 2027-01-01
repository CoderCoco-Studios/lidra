module Week "Show what a bug does."

fn first(days: List<Text>) -> Text { days.first() else bug "A week is never empty, but this one has {days.count} days." }

fn main(terminal: system.Terminal) {
  terminal.print("start")
  terminal.print(first([]))
  terminal.print("never printed")
}
