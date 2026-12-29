goal Desk "A person at a computer works with tabs, keys and a window of its own size."

app Try for Desk on native window, page
  state counts: Bool = false
  state note: Text = ""
  state count: Int = 0

action shows(it: Bool) { counts = it }
action typed(words: Text) { note = words }
action add() { count = count + 1 }

view Front(it: Try) {
  Page(title: "Desk") {
    Shortcut(label: "Add one", keys: [ControlKey, Character("n")], press: add())
    Shortcut(label: "Add too", keys: [Character("k")], press: add())
    Shortcut(label: "Add three", keys: [Numbered(5)], press: add())
    Tabs(tabs: [
      Tab(label: "Notes", selected: not it.counts, press: shows(false)),
      Tab(label: "Counts", selected: it.counts, press: shows(true)),
    ]) {
      Words("count {it.count}")
      if not it.counts {
        Field(label: "Note", text: it.note, change: Some(typed))
        Words("kept {it.note}")
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
