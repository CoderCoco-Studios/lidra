app Keys on terminal "Count with two shortcuts."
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

fn main(screen: system.Screen) { screen.run(Front) }
