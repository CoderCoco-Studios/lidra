goal Task "Change one task."

app Task for Task on page, terminal, window
  state place: Place = Tasks
  state repeat: Text = "Never"
  state due: Option<Date> = None
  state word: Text = ""
  state entered: Text = ""

import red from file "red.png"

type Place = Tasks | Settings | Account

action show(there: Place) { place = there }
action repeats(option: Text) { repeat = option }
action falls(day: Date) { if day.year > 2025 { due = Some(day) } }
action typed(letters: Text) { word = letters }
action enter() { entered = word }

view Front(app_now: Task) {
  Tabs(tabs: [
    Tab(label: "Tasks", selected: app_now.place == Tasks, press: show(Tasks)),
    Tab(label: "Settings", selected: app_now.place == Settings, press: show(Settings)),
    Pictured(label: "Account", selected: app_now.place == Account, press: show(Account), picture: Packed(red)),
  ]) {
    match app_now.place {
      Tasks => {
        Choice(label: "Repeat", options: ["Never", "Daily"], chosen: app_now.repeat, change: repeats)
        DayField(label: "Due", day: app_now.due, change: falls)
      }
      Settings => Words("Nothing to set")
      Account => {
        Field(label: "Password", text: app_now.word, change: Some(typed), enter: Some(enter()), kind: Secret)
        Field(label: "Mail", text: "a@b.example", kind: Email)
        Readout(label: "Entered", words: app_now.entered)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
