goal Door "Show who is at the door."

app Door for Door
  state note: Text = ""

import CameraView, Which, Seen from lidra "codercoco-studios/camera" for Door

action heard(seen: Seen) {
  note = if seen is Started { "Ready" } else { "" }
}

view Front(door: Door) {
  Page(title: "Door") {
    CameraView(label: "Front door", which: FrontCamera, tell: heard)
    Words(door.note)
  }
}

fn main(screen: Screen) { screen.run(Front) }
