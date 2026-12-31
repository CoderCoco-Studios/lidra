goal Door "Show who is at the door."

app Door for Door
  state seen: Int = 0

action saw(count: Int) { seen = count }

import view Eye(
  label: Text,
  back: Bool,
  tell: fn(Int) -> Action,
) from file "eye.js" for Door
  device "camera" "It shows the door."

view Front(door: Door) {
  Column {
    Words("Seen: {door.seen}")
    Eye(label: "Door camera", back: false, tell: saw)
  }
}

fn main(screen: Screen) { screen.run(Front) }
