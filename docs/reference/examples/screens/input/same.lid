app Same "Count with two shortcuts."
  state count: Int = 0

action more() { count += 1 }
action less() { count -= 1 }

view Front(same: Same) {
  Page(title: "Same") {
    Words("Count: {same.count}")
    Shortcut(label: "More", keys: [Character("m")], press: more())
    Shortcut(label: "Less", keys: [Character("m")], press: less())
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test doing [Press("More")] shows ["Count: 1"]
