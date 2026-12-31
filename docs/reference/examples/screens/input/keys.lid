goal Keys "Count with two shortcuts."

app Keys for Keys on terminal
  state count: Int = 0

action more() { count += 1 }
action less() { count -= 1 }

view Front(keys: Keys) {
  Page(title: "Keys") {
    Words("Count: {keys.count}")
    Shortcut(label: "More", keys: [ControlKey, Character("c")], press: more())
    Shortcut(label: "Less", keys: [ShiftKey, Character("l")], press: less())
  }
}

fn main(screen: Screen) { screen.run(Front) }
