goal Door "See who is at the door."

app Door for Door on page
  state note: Text = "Waiting"

import CameraView,
  Which,
  Seen,
  takes from lidra "codercoco-studios/camera" for Door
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

fn main(screen: Screen) { screen.run(Front) }
