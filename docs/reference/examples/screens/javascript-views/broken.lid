app Broken "Show a dial."
  state level: Int = 0

import view Dial(
  level: Int,
  screen: system.Screen,
  tell: fn(Int, Int) -> Action,
) from file "bad.js"
  device "webcam" "To look at the dial."

action set(value: Int) { level = value }

view Front(broken: Broken) {
  Page(title: "Broken") {
    Words("Level {broken.level}")
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
