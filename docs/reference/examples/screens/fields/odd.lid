goal Odd "Pick how often a task repeats."

app Odd for Odd
  state repeat: Text = "Sometimes"
  state due: Option<Date> = None

action repeats(option: Text) { repeat = option }
action falls(day: Date) { due = Some(day) }

view Front(odd: Odd) {
  Page(title: "Odd") {
    Choice(
      label: "Repeat",
      options: ["Never", "Daily"],
      chosen: odd.repeat,
      change: repeats,
    )
    DayField(label: "Due", day: odd.due, change: falls)
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Pick(label: "Repeat", option: "Daily")] shows ["Repeat: Daily"]
