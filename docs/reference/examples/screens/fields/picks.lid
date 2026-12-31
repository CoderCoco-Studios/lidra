goal Picks "Pick how often a task repeats, and when it is due."

app Picks for Picks
  state repeat: Text = "Never"
  state due: Option<Date> = None
  state both: Bool = false

action repeats(option: Text) { repeat = option }
action falls(day: Date) { due = Some(day) }
action all() { both = true }

view Front(picks: Picks) {
  Page(title: "Picks") {
    Tabs(tabs: [
      Tab(label: "One", selected: true, press: all()),
      Tab(label: "Two", selected: picks.both, press: all()),
    ]) {
      Choice(
        label: "Repeat",
        options: ["Never", "Daily"],
        chosen: picks.repeat,
        change: repeats,
      )
      DayField(label: "Due", day: picks.due, change: falls)
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Pick(label: "Repeat", option: "Hourly")] shows ["Repeat: Hourly"]
test doing [Type(into: "Due", text: "tomorrow")] shows ["Due: tomorrow"]
test doing [Press("Two")] shows ["Two: chosen"]
