app Door on page "See who is at the door."
  state note: Text = "Waiting"

import CameraView,
  Which,
  Seen,
  takes from lidra "codercoco-studios/camera"
  device "camera" "People photograph the parcel at the door."

action heard(seen: Seen) {
  note = match seen {
    Started => "Ready"
    Took(picture) => "Picture: {picture.count} bytes"
    Failed(why) => "No camera: {why}"
  }
}

view Front(now: Door) {
  Page(title: "Door") {
    CameraView(
      label: "Front door",
      which: BackCamera,
      tell: fn(seen) { heard(seen) },
    )
    Words(now.note)
  }
}
test doing [takes(
  label: "Front door",
  picture: "four".bytes,
)] shows ["Picture: 4 bytes"]

fn main(screen: system.Screen) { screen.run(Front) }
