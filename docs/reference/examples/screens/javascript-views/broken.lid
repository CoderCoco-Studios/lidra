goal Broken "Show a dial."

app Broken for Broken
  state level: Int = 0

import view Dial(
  level: Int,
  screen: Screen,
  tell: fn(Int, Int) -> Action,
) from file "bad.js" for Broken
  device "webcam" "To look at the dial."

action set(value: Int) { level = value }

view Front(broken: Broken) {
  Page(title: "Broken") {
    Words("Level {broken.level}")
  }
}

fn main(screen: Screen) { screen.run(Front) }
