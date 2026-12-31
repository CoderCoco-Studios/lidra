goal Holders "Show each element that holds others."

app Holders for Holders
  state asking: Bool = false
  state picking: Bool = false
  state day: Text = "Monday"

action ask() { asking = true }
action answer() { asking = false }
action show() { picking = true }
action hide() { picking = false }

action pick(name: Text) {
  day = name
  picking = false
}

view Days(chosen: Text) {
  Column(gap: Tiny) {
    for name in ["Monday", "Tuesday", "Wednesday"] keyed name {
      Tile(label: name, press: pick(name), selected: Some(name == chosen)) {
        Words(name)
      }
    }
  }
}

view Front(holders: Holders) {
  Page(title: "Holders") {
    Column(gap: Medium) {
      Row(gap: Small, align: Middle) {
        Words("Row:")
        Button(label: "One", press: ask())
        Button(label: "Two", press: ask())
      }
      Grid(columns: [Fit, Share(1), Exactly(80)], gap: Small) {
        Words("Tea")
        Words("Green, loose")
        Words("4.50")
        Words("Coffee")
        Words("Beans, dark")
        Words("7.20")
      }
      Stack(look: [Width(240), Height(60), Fill(Panel)]) {
        Words("Under")
        Words("New", look: [Placed(across: End, down: Start)])
      }
      Scroll(label: Some("Log"), look: [Height(60)]) {
        for line in ["first", "second", "third", "fourth", "fifth"] keyed line {
          Words(line)
        }
      }
      Feed(label: "Chat") {
        Words("Hello")
        Words("Hello to you")
      }
      Popup(shows: Days(holders.day), open: holders.picking, close: hide()) {
        Button(label: "Day: {holders.day}", press: show())
      }
      Hint(words: "Asks before anything is deleted.") {
        Button(label: "Delete all", press: ask(), tone: Danger)
      }
      if holders.asking {
        Sheet(title: "Delete everything?", close: Some(answer())) {
          Button(label: "Keep it", press: answer())
        }
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Holders()).read() == [
  "Holders",
  "Row:",
  "One",
  "Two",
  "Tea",
  "Green, loose",
  "4.50",
  "Coffee",
  "Beans, dark",
  "7.20",
  "Under",
  "New",
  "Log",
  "first",
  "second",
  "third",
  "fourth",
  "fifth",
  "Chat",
  "Hello",
  "Hello to you",
  "Day: Monday",
  "Delete all",
  "Asks before anything is deleted.",
]
test doing [Press("Day: Monday")] shows ["Monday: on", "Tuesday: off"]
test doing [Press("Day: Monday"), Press("Tuesday")] shows ["Day: Tuesday"]
test doing [Press("Delete all")] shows ["Delete everything?", "Keep it"]
test {
  const screen = Screen.mock(steps: [Press("Delete all"), Back])
  screen.run(Front)
  not screen.read().contains("Delete everything?")
}
