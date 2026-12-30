goal Week "Show what a bug does."

module Week for Week

fn first(days: List<Text>) -> Text { days.first() else bug "A week is never empty, but this one has {days.count} days." }

fn main(terminal: Terminal) {
  terminal.print("start")
  terminal.print(first([]))
  terminal.print("never printed")
}
