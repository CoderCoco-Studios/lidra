goal Same "Count with two shortcuts."

app Same for Same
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

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("More")] shows ["Count: 1"]
