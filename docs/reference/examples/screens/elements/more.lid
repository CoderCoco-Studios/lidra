goal More "Show the elements for choosing, pictures, files and keys."

app More for More
  state place: Place = Tasks
  state repeat: Text = "Never"
  state due: Option<Date> = None
  state secret: Text = ""
  state said: Text = "Nothing yet"

import leaf from file "leaf.png"

type Place = Tasks | Settings

action go(where: Place) { place = where }
action repeats(how: Text) { repeat = how }
action falls(day: Date) { due = Some(day) }
action typed(words: Text) { secret = words }
action got(files: List<Given>) { said = "{files.count} files" }
action dropped(drop: Drop) { said = "Moved {drop.across} across" }
action saved() { said = "Saved" }

fn sign(room: Size) -> List<Shape> {
  [
    Painted(
      look: [Fill(Accent)],
      shapes: [Box(left: 0, top: 0, wide: room.wide, tall: room.tall)],
    ),
    Part(label: "Sun", shapes: [Oval(left: 10, top: 10, wide: 30, tall: 30)]),
  ]
}

view Front(more: More) {
  Page(title: "More") {
    Tabs(tabs: [
      Tab(label: "Tasks", selected: more.place == Tasks, press: go(Tasks)),
      Tab(
        label: "Settings",
        selected: more.place == Settings,
        press: go(Settings),
      ),
    ]) {
      match more.place {
        Tasks => Column(gap: Small) {
          Choice(
            label: "Repeat",
            options: ["Never", "Daily"],
            chosen: more.repeat,
            change: repeats,
          )
          DayField(label: "Due", day: more.due, change: falls)
          Field(
            label: "Password",
            text: more.secret,
            change: Some(typed),
            kind: Secret,
          )
          Picture(
            label: "A leaf",
            from: Packed(leaf),
            look: [Width(120), Height(48)],
          )
          Drawing(label: "Sign", draw: sign, look: [Width(120), Height(50)])
          Picker(label: "Add a file", given: got)
          Landing(label: "Drop files here", given: Some(got)) {
            Words("Drop files here")
          }
          Drag(label: "Handle", along: Across, drop: dropped) {
            Words("Drag me")
          }
          Shortcut(
            label: "Save",
            keys: [CommandKey, Character("s")],
            press: saved(),
          )
          Words(more.said)
        }
        Settings => Words("No settings yet.")
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(More()).read() == [
  "More",
  "Tasks: chosen",
  "Settings",
  "Repeat: Never",
  "Due:",
  "Password:",
  "A leaf",
  "Sign",
  "Sun",
  "Add a file",
  "Drop files here",
  "Drop files here",
  "Handle",
  "Drag me",
  "Nothing yet",
]
test doing [
  Pick(label: "Repeat", option: "Daily"),
  Type(into: "Due", text: "2026-12-26"),
  Type(into: "Password", text: "pear"),
  Press("Save"),
] shows ["Repeat: Daily", "Due: 2026-12-26", "Password: hidden", "Saved"]
test doing [Give(
  label: "Add a file",
  files: [Given(name: "a.txt", kind: "text/plain", bytes: "hi".bytes)],
)] shows ["1 files"]
test doing [LetGo(
  label: "Handle",
  across: 40,
  down: 0,
  onto: None,
)] shows ["Moved 40 across"]
test doing [Press("Settings")] shows ["Settings: chosen", "No settings yet."]
